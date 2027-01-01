use std::collections::BTreeMap;

use agon_shared::content::hide_secrets;
use agon_shared::git::{GitError, run_git};
use tokio::sync::Mutex;

use super::task_files::TaskFile;
use crate::agents::{FileDiff, FileDiffKind};

const EMPTY_FILE: &str = "/dev/null";
const HUNK_START: &str = "@@ ";
const LINE_BREAK: &str = "\n";
const OBJECT_POSITION: usize = 2;
const MAXIMUM_PATCH_CHARACTERS: usize = 64_000;
const PATCH_OPTIONS: [&str; 5] = [
    "diff",
    "--no-ext-diff",
    "--no-textconv",
    "--no-color",
    "--unified=3",
];

type StoredVersion = Option<String>;

#[derive(Debug, Default)]
pub(crate) struct FileVersions {
    latest: Mutex<BTreeMap<String, StoredVersion>>,
}

impl FileVersions {
    pub(crate) async fn describe_change(
        &self,
        file: &TaskFile,
    ) -> Result<Option<FileDiff>, GitError> {
        let is_unreadable =
            !file.is_missing() && !file.is_stored_in_worktree();
        if is_unreadable {
            return Ok(None);
        }

        let mut latest = self.latest.lock().await;
        let old_version = match latest.get(&file.shown_path) {
            Some(version) => version.clone(),
            None => find_committed_version(file).await?,
        };
        let new_version = store_current_version(file).await?;
        if old_version == new_version {
            latest.insert(file.shown_path.clone(), new_version);
            return Ok(None);
        }
        let kind = match (&old_version, &new_version) {
            (None, _) => FileDiffKind::Created,
            (_, None) => FileDiffKind::Deleted,
            _ => FileDiffKind::Updated,
        };
        let patch =
            compare_versions(file, old_version, new_version.clone()).await?;
        latest.insert(file.shown_path.clone(), new_version);
        Ok(Some(FileDiff {
            path: file.shown_path.clone(),
            kind,
            patch,
        }))
    }
}

async fn find_committed_version(
    file: &TaskFile,
) -> Result<StoredVersion, GitError> {
    let listing = ["ls-tree", "HEAD", "--", &file.path];
    let tree_record = run_git(&file.worktree, &listing).await?;
    let object = tree_record.split_whitespace().nth(OBJECT_POSITION);
    Ok(object.map(str::to_owned))
}

async fn store_current_version(
    file: &TaskFile,
) -> Result<StoredVersion, GitError> {
    if file.is_missing() {
        return Ok(None);
    }
    let storing = ["hash-object", "-w", "--", &file.path];
    let object = run_git(&file.worktree, &storing).await?;
    Ok(Some(object.trim().to_owned()))
}

async fn compare_versions(
    file: &TaskFile,
    old_version: StoredVersion,
    new_version: StoredVersion,
) -> Result<String, GitError> {
    let old_object = name_stored_object(file, old_version).await?;
    let new_object = name_stored_object(file, new_version).await?;

    let mut comparing = PATCH_OPTIONS.to_vec();
    comparing.extend([old_object.as_str(), new_object.as_str()]);
    let comparison = run_git(&file.worktree, &comparing).await?;
    let patch = hide_secrets(&keep_hunks(&comparison));
    if patch.chars().count() > MAXIMUM_PATCH_CHARACTERS {
        return Ok(String::new());
    }
    Ok(patch)
}

async fn name_stored_object(
    file: &TaskFile,
    version: StoredVersion,
) -> Result<String, GitError> {
    if let Some(object) = version {
        return Ok(object);
    }
    let storing = ["hash-object", "-w", EMPTY_FILE];
    let empty_object = run_git(&file.worktree, &storing).await?;
    Ok(empty_object.trim().to_owned())
}

fn keep_hunks(comparison: &str) -> String {
    let header_ending = format!("{LINE_BREAK}{HUNK_START}");
    match comparison.split_once(&header_ending) {
        Some((_header, hunks)) => format!("{HUNK_START}{hunks}"),
        None => String::new(),
    }
}
