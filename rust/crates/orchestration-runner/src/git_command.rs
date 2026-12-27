use std::io;
use std::path::{Path, PathBuf};

use orchestration_hub::clone_worktrees::CloneWorktree;
use orchestration_hub::git_folder_escapes::{
    GitFolderProblem, refuse_git_folder_escapes,
};
use orchestration_hub::guarded_git::{
    GitEnvironment, guard_git, guard_git_push, name_git_folders,
};
use thiserror::Error;
use tokio::process::Command;

pub(crate) const REMOTE_NAME: &str = "origin";

const GIT_PROGRAM: &str = "git";
const PUSH_COMMAND: &str = "push";
const WORKING_FOLDER_VARIABLE: &str = "GIT_WORK_TREE";
const INDEX_FILE_VARIABLE: &str = "GIT_INDEX_FILE";
const LIVE_INDEX_NAME: &str = "index";
const ARGUMENT_SEPARATOR: &str = " ";

#[derive(Debug, Error)]
pub enum GitError {
    #[error("could not start git: {0}")]
    Start(#[source] io::Error),
    #[error("git {arguments} failed: {output}")]
    Failed { arguments: String, output: String },
    #[error("{0} has no git repository of its own")]
    NoOwnRepository(String),
    #[error(transparent)]
    GitFolder(#[from] GitFolderProblem),
    #[error("a repository inside {0} has an unreadable name")]
    UnreadableName(String),
}

pub(crate) async fn run_git(
    worktree: &CloneWorktree,
    arguments: &[&str],
) -> Result<String, GitError> {
    let git = prepare_git(worktree, guard_git(), arguments)?;
    let output = finish_git(git, arguments).await?;
    Ok(String::from_utf8_lossy(&output).into_owned())
}

pub(crate) async fn run_git_with_index(
    worktree: &CloneWorktree,
    index_file: &Path,
    arguments: &[&str],
) -> Result<Vec<u8>, GitError> {
    let mut git = prepare_git(worktree, guard_git(), arguments)?;
    git.env(INDEX_FILE_VARIABLE, index_file);
    finish_git(git, arguments).await
}

pub(crate) async fn push_to_origin(
    worktree: &CloneWorktree,
    refspec: &str,
) -> Result<(), GitError> {
    let arguments = [PUSH_COMMAND, REMOTE_NAME, refspec];
    let git = prepare_git(worktree, guard_git_push(), &arguments)?;
    finish_git(git, &arguments).await?;
    Ok(())
}

pub(crate) fn locate_live_index(
    worktree: &CloneWorktree,
) -> Result<PathBuf, GitError> {
    Ok(find_own_git_folder(worktree)?.join(LIVE_INDEX_NAME))
}

pub(crate) fn find_own_git_folder(
    worktree: &CloneWorktree,
) -> Result<PathBuf, GitError> {
    worktree.find_git_folder().ok_or_else(|| {
        let folder = worktree.folder.display().to_string();
        GitError::NoOwnRepository(folder)
    })
}

fn prepare_git(
    worktree: &CloneWorktree,
    guard: GitEnvironment,
    arguments: &[&str],
) -> Result<Command, GitError> {
    let git_folder = find_own_git_folder(worktree)?;
    refuse_git_folder_escapes(&worktree.clone_git_folder)?;
    let mut git = Command::new(GIT_PROGRAM);
    git.args(arguments)
        .envs(guard)
        .envs(name_git_folders(&git_folder, &worktree.clone_git_folder))
        .env(WORKING_FOLDER_VARIABLE, &worktree.folder)
        .current_dir(&worktree.folder);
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
