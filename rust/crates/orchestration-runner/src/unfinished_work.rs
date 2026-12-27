use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::string::FromUtf8Error;

use orchestration_hub::clone_worktrees::CloneWorktree;
use thiserror::Error;

use crate::change_staging::stage_changes;
use crate::git_command::{
    GitError, find_own_git_folder, locate_live_index, run_git,
    run_git_with_index,
};

const SCRATCH_INDEX_NAME: &str = "agon-unfinished-work-index";
const SAVED_PATCH_NAME: &str = "agon-unfinished-work.patch";
const PATCH_WRITING: [&str; 7] = [
    "diff-index",
    "--cached",
    "--patch",
    "--binary",
    "--no-ext-diff",
    "--no-textconv",
    "HEAD",
];

#[derive(Debug, Error)]
pub enum UnfinishedWorkError {
    #[error(transparent)]
    Git(#[from] GitError),
    #[error("could not handle the unfinished work file: {0}")]
    File(#[from] io::Error),
    #[error("the unfinished work is not text: {0}")]
    NotText(#[from] FromUtf8Error),
    #[error("the unfinished work names the unknown repository {0}")]
    UnknownRepository(String),
}

fn name_file_beside_clone(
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
) -> Result<String, UnfinishedWorkError> {
    let live_index = locate_live_index(worktree)?;
    let scratch_index = name_file_beside_clone(worktree, SCRATCH_INDEX_NAME)?;
    fs::copy(&live_index, &scratch_index)?;

    let patch = read_staged_patch(worktree, &scratch_index).await;
    fs::remove_file(&scratch_index)?;
    Ok(String::from_utf8(patch?)?)
}

async fn read_staged_patch(
    worktree: &CloneWorktree,
    scratch_index: &Path,
) -> Result<Vec<u8>, GitError> {
    stage_changes(worktree, scratch_index).await?;
    run_git_with_index(worktree, scratch_index, &PATCH_WRITING).await
}

pub async fn apply_repository_patch(
    worktree: &CloneWorktree,
    patch: &str,
) -> Result<(), UnfinishedWorkError> {
    let patch_file = name_file_beside_clone(worktree, SAVED_PATCH_NAME)?;
    fs::write(&patch_file, patch)?;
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
