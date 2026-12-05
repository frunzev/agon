use std::io;
use std::path::Path;

use orchestration_core::git_ceiling::{
    GIT_CEILING_VARIABLE, name_git_ceiling,
};
use orchestration_hub::worktrees::is_git_checkout;
use thiserror::Error;
use tokio::process::Command;

pub(crate) const REMOTE_NAME: &str = "origin";

const GIT_PROGRAM: &str = "git";
const TERMINAL_PROMPT_VARIABLE: &str = "GIT_TERMINAL_PROMPT";
const TERMINAL_PROMPT_DISABLED: &str = "0";
const INDEX_FILE_VARIABLE: &str = "GIT_INDEX_FILE";
const ARGUMENT_SEPARATOR: &str = " ";

#[derive(Debug, Error)]
pub enum GitError {
    #[error("could not start git: {0}")]
    Start(#[source] io::Error),
    #[error("git {arguments} failed: {output}")]
    Failed { arguments: String, output: String },
    #[error("{0} has no git repository of its own")]
    NoOwnRepository(String),
}

pub(crate) async fn run_git(
    worktree: &Path,
    arguments: &[&str],
) -> Result<String, GitError> {
    let git = prepare_git(worktree, arguments)?;
    let output = finish_git(git, arguments).await?;
    Ok(String::from_utf8_lossy(&output).into_owned())
}

pub(crate) async fn run_git_with_index(
    worktree: &Path,
    index_file: &Path,
    arguments: &[&str],
) -> Result<Vec<u8>, GitError> {
    let mut git = prepare_git(worktree, arguments)?;
    git.env(INDEX_FILE_VARIABLE, index_file);
    finish_git(git, arguments).await
}

fn prepare_git(
    worktree: &Path,
    arguments: &[&str],
) -> Result<Command, GitError> {
    if !is_git_checkout(worktree) {
        let folder = worktree.display().to_string();
        return Err(GitError::NoOwnRepository(folder));
    }

    let mut git = Command::new(GIT_PROGRAM);
    git.args(arguments)
        .env(TERMINAL_PROMPT_VARIABLE, TERMINAL_PROMPT_DISABLED)
        .current_dir(worktree);
    if let Some(ceiling) = name_git_ceiling(worktree) {
        git.env(GIT_CEILING_VARIABLE, ceiling);
    }
    Ok(git)
}

async fn finish_git(
    mut git: Command,
    arguments: &[&str],
) -> Result<Vec<u8>, GitError> {
    let output = git.output().await.map_err(GitError::Start)?;

    if !output.status.success() {
        let problem = String::from_utf8_lossy(&output.stderr);
        return Err(GitError::Failed {
            arguments: arguments.join(ARGUMENT_SEPARATOR),
            output: problem.trim().to_string(),
        });
    }
    Ok(output.stdout)
}
