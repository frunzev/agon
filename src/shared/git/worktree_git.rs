use std::io;
use std::path::PathBuf;
use std::process::Command;

use thiserror::Error;

use super::git_data::GIT_DIRECTORY_NAME;
use super::git_folder_escapes::{GitFolderProblem, refuse_git_folder_escapes};
use crate::processes::CommandSpecification;

const ARGUMENT_SEPARATOR: &str = " ";

#[derive(Debug, Error)]
pub enum WorktreeError {
    #[error("could not change the folder {path:?}: {source}")]
    ChangeFolder {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
    #[error("could not resolve the folder {path:?}: {source}")]
    ResolveFolder {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
    #[error("could not read the folder {path:?}: {source}")]
    ReadFolder {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
    #[error("the folder {0:?} is taken by a file or a link, not a folder")]
    BlockedFolder(PathBuf),
    #[error("the git settings {0:?} are missing or are only a link")]
    DisguisedGitSettings(PathBuf),
    #[error(transparent)]
    GitFolder(#[from] GitFolderProblem),
    #[error("could not start git: {0}")]
    StartGit(#[source] io::Error),
    #[error("git {arguments} failed: {output}")]
    GitFailed { arguments: String, output: String },
    #[error("the repository {0} has no commit yet")]
    EmptyRepository(String),
}

pub fn run_worktree_git(
    command: &CommandSpecification,
) -> Result<(), WorktreeError> {
    read_git_output(command)?;
    Ok(())
}

pub fn has_git_output(
    command: &CommandSpecification,
) -> Result<bool, WorktreeError> {
    Ok(!read_git_output(command)?.is_empty())
}

pub fn read_git_output(
    command: &CommandSpecification,
) -> Result<String, WorktreeError> {
    let mut git = Command::new(&command.program);
    git.args(&command.arguments).envs(&command.environment);
    if let Some(directory) = &command.working_directory {
        refuse_git_folder_escapes(&directory.join(GIT_DIRECTORY_NAME))?;
        git.current_dir(directory);
    }

    let output = git.output().map_err(WorktreeError::StartGit)?;
    if output.status.success() {
        return Ok(String::from_utf8_lossy(&output.stdout).into_owned());
    }
    Err(WorktreeError::GitFailed {
        arguments: command.arguments.join(ARGUMENT_SEPARATOR),
        output: String::from_utf8_lossy(&output.stderr).trim().to_string(),
    })
}
