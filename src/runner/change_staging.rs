use std::collections::BTreeSet;
use std::path::Path;

use orchestration_hub::clone_worktrees::CloneWorktree;

use crate::agents_file::AGENTS_FILE_NAME;
use crate::git_command::{GitError, run_git_with_index};

const TRACKED_LISTING: [&str; 3] = ["ls-files", "--stage", "-z"];
const UNTRACKED_LISTING: [&str; 4] =
    ["ls-files", "--others", "--exclude-standard", "-z"];
const NESTED_REPOSITORY_MODE: &[u8] = b"160000 ";
const RECORD_SEPARATOR: u8 = b'\0';
const NAME_SEPARATOR: u8 = b'\t';
const FOLDER_ENDING: &[u8] = b"/";

pub(crate) async fn stage_changes(
    worktree: &CloneWorktree,
    index_file: &Path,
) -> Result<(), GitError> {
    let mut staging = vec!["add".to_owned(), "--all".to_owned()];
    staging.extend(["--".to_owned(), ".".to_owned()]);
    for nested in list_nested_repositories(worktree, index_file).await? {
        staging.push(exclude_path(&nested));
    }
    let staging: Vec<&str> = staging.iter().map(String::as_str).collect();
    run_git_with_index(worktree, index_file, &staging).await?;

    let unstaging = ["reset", "--quiet", "--", AGENTS_FILE_NAME];
    run_git_with_index(worktree, index_file, &unstaging).await?;
    Ok(())
}

pub(crate) fn exclude_path(path: &str) -> String {
    format!(":(exclude,literal){path}")
}

async fn list_nested_repositories(
    worktree: &CloneWorktree,
    index_file: &Path,
) -> Result<BTreeSet<String>, GitError> {
    let tracked =
        run_git_with_index(worktree, index_file, &TRACKED_LISTING).await?;
    let untracked =
        run_git_with_index(worktree, index_file, &UNTRACKED_LISTING).await?;

    let tracked_records = tracked.split(|byte| *byte == RECORD_SEPARATOR);
    let untracked_names = untracked.split(|byte| *byte == RECORD_SEPARATOR);
    let nested_names = tracked_records
        .filter_map(name_tracked_repository)
        .chain(untracked_names.filter_map(name_untracked_repository));
    let mut nested_repositories = BTreeSet::new();
    for name in nested_names {
        let readable_name = std::str::from_utf8(name).map_err(|_| {
            let folder = worktree.folder.display().to_string();
            GitError::UnreadableName(folder)
        })?;
        nested_repositories.insert(readable_name.to_owned());
    }
    Ok(nested_repositories)
}

fn name_tracked_repository(record: &[u8]) -> Option<&[u8]> {
    let nested = record.strip_prefix(NESTED_REPOSITORY_MODE)?;
    let name_start = nested.iter().position(|byte| *byte == NAME_SEPARATOR)?;
    Some(&nested[name_start + 1..])
}

fn name_untracked_repository(name: &[u8]) -> Option<&[u8]> {
    name.strip_suffix(FOLDER_ENDING)
}
