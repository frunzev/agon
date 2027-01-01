use std::collections::BTreeSet;
use std::fs::{self, File};
use std::io;
use std::path::Path;

use agon_shared::git::{
    CloneWorktree, GitError, feed_git_with_index, run_git_with_index,
};

const TRACKED_LISTING: [&str; 3] = ["ls-files", "--stage", "-z"];
const UNTRACKED_LISTING: [&str; 4] =
    ["ls-files", "--others", "--exclude-standard", "-z"];
const STAGING: [&str; 4] = [
    "add",
    "--all",
    "--pathspec-from-file=-",
    "--pathspec-file-nul",
];
const EVERYTHING: &[u8] = b".\0";
const EXCLUSION: &[u8] = b":(exclude,literal)";
const NESTED_REPOSITORY_MODE: &[u8] = b"160000 ";
const RECORD_SEPARATOR: u8 = b'\0';
const NAME_SEPARATOR: u8 = b'\t';
const FOLDER_ENDING: &[u8] = b"/";

pub type FileNames = BTreeSet<Vec<u8>>;

pub(crate) async fn stage_changes(
    worktree: &CloneWorktree,
    index_file: &Path,
) -> Result<(), GitError> {
    stage_changes_except(worktree, index_file, FileNames::new()).await
}

pub(crate) async fn stage_changes_except(
    worktree: &CloneWorktree,
    index_file: &Path,
    mut left_out: FileNames,
) -> Result<(), GitError> {
    left_out.extend(list_nested_repositories(worktree, index_file).await?);
    let wanted_paths = name_everything_except(&left_out);
    feed_git_with_index(worktree, index_file, &STAGING, &wanted_paths).await?;
    Ok(())
}

#[must_use]
pub fn name_everything_except(left_out: &FileNames) -> Vec<u8> {
    let mut wanted_paths = EVERYTHING.to_vec();
    for path in left_out {
        wanted_paths.extend_from_slice(EXCLUSION);
        wanted_paths.extend_from_slice(path);
        wanted_paths.push(RECORD_SEPARATOR);
    }
    wanted_paths
}

pub async fn list_nested_repositories(
    worktree: &CloneWorktree,
    index_file: &Path,
) -> Result<FileNames, GitError> {
    let tracked =
        run_git_with_index(worktree, index_file, &TRACKED_LISTING).await?;
    let untracked =
        run_git_with_index(worktree, index_file, &UNTRACKED_LISTING).await?;

    let tracked_records = tracked.split(|byte| *byte == RECORD_SEPARATOR);
    let untracked_names = untracked.split(|byte| *byte == RECORD_SEPARATOR);
    let nested_names = tracked_records
        .filter_map(name_tracked_repository)
        .chain(untracked_names.filter_map(name_untracked_repository));
    Ok(nested_names.map(<[u8]>::to_vec).collect())
}

pub(crate) async fn list_new_files(
    worktree: &CloneWorktree,
    index_file: &Path,
) -> Result<FileNames, GitError> {
    let untracked =
        run_git_with_index(worktree, index_file, &UNTRACKED_LISTING).await?;
    let names = untracked.split(|byte| *byte == RECORD_SEPARATOR);
    Ok(names
        .filter(|name| !name.is_empty())
        .map(<[u8]>::to_vec)
        .collect())
}

pub(crate) fn copy_with_its_time(
    source: &Path,
    copy: &Path,
) -> Result<(), io::Error> {
    fs::copy(source, copy)?;
    let changed_at = source.metadata()?.modified()?;
    File::options()
        .write(true)
        .open(copy)?
        .set_modified(changed_at)
}

fn name_tracked_repository(record: &[u8]) -> Option<&[u8]> {
    let nested = record.strip_prefix(NESTED_REPOSITORY_MODE)?;
    let name_start = nested.iter().position(|byte| *byte == NAME_SEPARATOR)?;
    Some(&nested[name_start + 1..])
}

fn name_untracked_repository(name: &[u8]) -> Option<&[u8]> {
    name.strip_suffix(FOLDER_ENDING)
}
