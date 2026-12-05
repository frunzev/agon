use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::string::FromUtf8Error;

use thiserror::Error;

use crate::agents_file::AGENTS_FILE_NAME;
use crate::git_command::{GitError, run_git, run_git_with_index};

const LIVE_INDEX_NAME: &str = "index";
const SCRATCH_INDEX_NAME: &str = "agon-unfinished-work-index";
const SAVED_PATCH_NAME: &str = "agon-unfinished-work.patch";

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

async fn locate_git_path(
    worktree: &Path,
    name: &str,
) -> Result<PathBuf, GitError> {
    let located =
        run_git(worktree, &["rev-parse", "--git-path", name]).await?;
    Ok(worktree.join(located.trim()))
}

pub async fn read_repository_patch(
    worktree: &Path,
) -> Result<String, UnfinishedWorkError> {
    let live_index = locate_git_path(worktree, LIVE_INDEX_NAME).await?;
    let scratch_index = locate_git_path(worktree, SCRATCH_INDEX_NAME).await?;
    fs::copy(&live_index, &scratch_index)?;

    let excluded_agents_file = format!(":(exclude){AGENTS_FILE_NAME}");
    let staging = ["add", "--all", "--", ".", excluded_agents_file.as_str()];
    let staged = run_git_with_index(worktree, &scratch_index, &staging).await;
    let difference = ["diff", "--cached", "--binary", "HEAD"];
    let patch = match staged {
        Ok(_) => {
            run_git_with_index(worktree, &scratch_index, &difference).await
        }
        Err(problem) => Err(problem),
    };
    fs::remove_file(&scratch_index)?;
    Ok(String::from_utf8(patch?)?)
}

pub async fn apply_repository_patch(
    worktree: &Path,
    patch: &str,
) -> Result<(), UnfinishedWorkError> {
    let patch_file = locate_git_path(worktree, SAVED_PATCH_NAME).await?;
    fs::write(&patch_file, patch)?;
    let patch_file_text = patch_file.display().to_string();
    let applying = ["apply", "--binary", patch_file_text.as_str()];
    let applied = run_git(worktree, &applying).await;
    fs::remove_file(&patch_file)?;
    applied?;
    Ok(())
}
