use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use agon_shared::git::{
    CloneWorktree, GitError, find_own_git_folder, locate_live_index, run_git,
    run_git_with_index,
};
use base64::DecodeError;
use thiserror::Error;

use super::change_staging::{exclude_path, stage_changes};
use super::patch_text::{read_patch_text, write_patch_text};
use crate::agents::AGENTS_FILE_NAME;
use crate::tasks::features::run_task::find_fresh_start;

const SCRATCH_INDEX_NAME: &str = "agon-unfinished-work-index";
const SAVED_PATCH_NAME: &str = "agon-unfinished-work.patch";
pub(crate) const PATCH_WRITING: [&str; 7] = [
    "diff-index",
    "--cached",
    "--patch",
    "--binary",
    "--no-ext-diff",
    "--no-textconv",
    "--ignore-submodules=all",
];

#[derive(Debug, Error)]
pub enum UnfinishedWorkError {
    #[error(transparent)]
    Git(#[from] GitError),
    #[error("could not handle the unfinished work file: {0}")]
    File(#[from] io::Error),
    #[error("the saved work is damaged: {0}")]
    Damaged(#[from] DecodeError),
    #[error("the unfinished work names the unknown repository {0}")]
    UnknownRepository(String),
    #[error("another step is still working in the same folder")]
    FolderInUse,
}

pub(crate) fn name_file_beside_clone(
    worktree: &CloneWorktree,
    name: &str,
) -> Result<PathBuf, GitError> {
    let git_folder = find_own_git_folder(worktree)?;
    let record_name = git_folder.file_name().unwrap_or_default();
    let file_name = format!("{name}-{}", record_name.to_string_lossy());
    Ok(worktree.clone_git_folder.with_file_name(file_name))
}

pub async fn read_repository_patch(
    worktree: &CloneWorktree,
    task_branch: &str,
    default_branch: &str,
) -> Result<String, UnfinishedWorkError> {
    let live_index = locate_live_index(worktree)?;
    let fresh_start =
        find_fresh_start(worktree, task_branch, default_branch).await?;
    let scratch_index = name_file_beside_clone(worktree, SCRATCH_INDEX_NAME)?;
    fs::copy(&live_index, &scratch_index)?;

    let patch =
        read_staged_patch(worktree, &scratch_index, &fresh_start).await;
    fs::remove_file(&scratch_index)?;
    Ok(write_patch_text(patch?))
}

async fn read_staged_patch(
    worktree: &CloneWorktree,
    scratch_index: &Path,
    fresh_start: &str,
) -> Result<Vec<u8>, GitError> {
    stage_changes(worktree, scratch_index).await?;
    let without_agents_file = exclude_path(AGENTS_FILE_NAME);
    let mut patch_writing = PATCH_WRITING.to_vec();
    patch_writing.extend(["--merge-base", fresh_start]);
    patch_writing.extend(["--", ".", &without_agents_file]);
    run_git_with_index(worktree, scratch_index, &patch_writing).await
}

pub async fn apply_repository_patch(
    worktree: &CloneWorktree,
    patch_text: &str,
) -> Result<(), UnfinishedWorkError> {
    let patch_file = name_file_beside_clone(worktree, SAVED_PATCH_NAME)?;
    fs::write(&patch_file, read_patch_text(patch_text)?)?;
    let patch_file_text = patch_file.display().to_string();
    let applying = [
        "apply",
        "--binary",
        "--whitespace=nowarn",
        patch_file_text.as_str(),
    ];
    let applied = run_git(worktree, &applying).await;
    fs::remove_file(&patch_file)?;
    applied?;
    Ok(())
}
