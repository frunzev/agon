use std::collections::BTreeMap;

use orchestration_core::secret_hiding::hide_secrets;
use orchestration_core::tool_activity::{FileDiff, FileDiffKind};
use tokio::sync::Mutex;

use crate::git_command::{GitError, run_git};
use crate::task_files::TaskFile;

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
        latest.insert(file.shown_path.clone(), new_version.clone());

        let kind = match (&old_version, &new_version) {
            (None, None) => return Ok(None),
            (None, Some(_)) => FileDiffKind::Created,
            (Some(_), None) => FileDiffKind::Deleted,
            (Some(old), Some(new)) if old == new => return Ok(None),
            (Some(_), Some(_)) => FileDiffKind::Updated,
        };
        let patch = compare_versions(file, old_version, new_version).await?;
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
    let storing = ["hash-object", "-w", EMPTY_FILE];
    let empty_object = run_git(&file.worktree, &storing).await?;
    let empty_version = empty_object.trim().to_owned();
    let old_object = old_version.unwrap_or_else(|| empty_version.clone());
    let new_object = new_version.unwrap_or(empty_version);

    let mut comparing = PATCH_OPTIONS.to_vec();
    comparing.extend([old_object.as_str(), new_object.as_str()]);
    let comparison = run_git(&file.worktree, &comparing).await?;
    let patch = hide_secrets(&keep_hunks(&comparison));
    if patch.chars().count() > MAXIMUM_PATCH_CHARACTERS {
        return Ok(String::new());
    }
    Ok(patch)
}

fn keep_hunks(comparison: &str) -> String {
    let header_ending = format!("{LINE_BREAK}{HUNK_START}");
    match comparison.split_once(&header_ending) {
        Some((_header, hunks)) => format!("{HUNK_START}{hunks}"),
        None => String::new(),
    }
}
