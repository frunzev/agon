use std::io;
use std::path::{Path, PathBuf};
use std::process::{Output, Stdio};

use thiserror::Error;
use tokio::io::AsyncWriteExt;
use tokio::process::Command;

use super::clone_worktrees::CloneWorktree;
use super::git_folder_escapes::{GitFolderProblem, refuse_git_folder_escapes};
use super::guarded_git::{GitEnvironment, guard_git, name_git_folders};
use crate::processes::{CommandSpecification, SupervisorError};

pub const REMOTE_NAME: &str = "origin";
pub const CHECKED_OUT_COMMIT: &str = "HEAD";

const GIT_PROGRAM: &str = "git";
const WORKING_FOLDER_VARIABLE: &str = "GIT_WORK_TREE";
const INDEX_FILE_VARIABLE: &str = "GIT_INDEX_FILE";
const LIVE_INDEX_NAME: &str = "index";
pub const ARGUMENT_SEPARATOR: &str = " ";

#[derive(Debug, Error)]
pub enum GitError {
    #[error("could not start git: {0}")]
    Start(#[source] io::Error),
    #[error("git {arguments} failed: {output}")]
    Failed { arguments: String, output: String },
    #[error(
        "the branch of this task is open in {0} with changes that are not \
         committed; commit them or switch to another branch, then start the \
         step again"
    )]
    OpenEditsInFolder(String),
    #[error("{0} has no git repository of its own")]
    NoOwnRepository(String),
    #[error(transparent)]
    GitFolder(#[from] GitFolderProblem),
    #[error(transparent)]
    Process(#[from] SupervisorError),
    #[error("a repository inside {0} has an unreadable name")]
    UnreadableName(String),
}

pub async fn run_git(
    worktree: &CloneWorktree,
    arguments: &[&str],
) -> Result<String, GitError> {
    let git = prepare_git(worktree, guard_git(), arguments)?;
    let output = finish_git(git, arguments).await?;
    Ok(String::from_utf8_lossy(&output).into_owned())
}

pub async fn run_git_with_input(
    worktree: &CloneWorktree,
    arguments: &[&str],
    input: &str,
) -> Result<String, GitError> {
    let git = prepare_git(worktree, guard_git(), arguments)?;
    let output = feed_git(git, input.as_bytes())
        .await
        .map_err(GitError::Start)?;
    let written_bytes = take_written_bytes(output, arguments)?;
    Ok(String::from_utf8_lossy(&written_bytes).into_owned())
}

pub async fn feed_git_with_index(
    worktree: &CloneWorktree,
    index_file: &Path,
    arguments: &[&str],
    input: &[u8],
) -> Result<Vec<u8>, GitError> {
    let mut git = prepare_git(worktree, guard_git(), arguments)?;
    git.env(INDEX_FILE_VARIABLE, index_file);
    let output = feed_git(git, input).await.map_err(GitError::Start)?;
    take_written_bytes(output, arguments)
}

pub async fn run_git_with_index(
    worktree: &CloneWorktree,
    index_file: &Path,
    arguments: &[&str],
) -> Result<Vec<u8>, GitError> {
    let mut git = prepare_git(worktree, guard_git(), arguments)?;
    git.env(INDEX_FILE_VARIABLE, index_file);
    finish_git(git, arguments).await
}

pub fn locate_live_index(
    worktree: &CloneWorktree,
) -> Result<PathBuf, GitError> {
    Ok(find_own_git_folder(worktree)?.join(LIVE_INDEX_NAME))
}

pub fn find_own_git_folder(
    worktree: &CloneWorktree,
) -> Result<PathBuf, GitError> {
    worktree.find_git_folder().ok_or_else(|| {
        let folder = worktree.folder.display().to_string();
        GitError::NoOwnRepository(folder)
    })
}

pub fn prepare_git(
    worktree: &CloneWorktree,
    guard: GitEnvironment,
    arguments: &[&str],
) -> Result<Command, GitError> {
    let command = describe_git(worktree, guard, arguments)?;
    let mut git = Command::new(command.program);
    git.args(command.arguments)
        .envs(command.environment)
        .current_dir(&worktree.folder);
    Ok(git)
}

pub fn describe_git(
    worktree: &CloneWorktree,
    guard: GitEnvironment,
    arguments: &[&str],
) -> Result<CommandSpecification, GitError> {
    let git_folder = find_own_git_folder(worktree)?;
    refuse_git_folder_escapes(&worktree.clone_git_folder)?;
    let mut environment = guard;
    environment
        .extend(name_git_folders(&git_folder, &worktree.clone_git_folder));
    environment.insert(
        WORKING_FOLDER_VARIABLE.to_owned(),
        worktree.folder.display().to_string(),
    );

    let mut own_arguments = Vec::new();
    for argument in arguments {
        own_arguments.push((*argument).to_owned());
    }
    Ok(CommandSpecification {
        program: GIT_PROGRAM.to_owned(),
        arguments: own_arguments,
        environment,
        working_directory: Some(worktree.folder.clone()),
    })
}

pub async fn finish_git(
    mut git: Command,
    arguments: &[&str],
) -> Result<Vec<u8>, GitError> {
    let output = git.output().await.map_err(GitError::Start)?;
    take_written_bytes(output, arguments)
}

async fn feed_git(mut git: Command, input: &[u8]) -> io::Result<Output> {
    let mut running = git
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    let mut git_input =
        running.stdin.take().ok_or(io::ErrorKind::BrokenPipe)?;
    let feeding = git_input.write_all(input).await;
    drop(git_input);

    let output = running.wait_with_output().await?;
    if output.status.success() {
        feeding?;
    }
    Ok(output)
}

fn take_written_bytes(
    output: Output,
    arguments: &[&str],
) -> Result<Vec<u8>, GitError> {
    if !output.status.success() {
        let says_no_error = output.stderr.is_empty();
        let problem = if says_no_error {
            &output.stdout
        } else {
            &output.stderr
        };
        return Err(GitError::Failed {
            arguments: arguments.join(ARGUMENT_SEPARATOR),
            output: String::from_utf8_lossy(problem).trim().to_string(),
        });
    }
    Ok(output.stdout)
}
