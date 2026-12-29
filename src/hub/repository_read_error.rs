use std::io;
use std::num::ParseIntError;

use orchestration_core::repository_paths::RepositoryPathProblem;
use thiserror::Error;

use crate::git_folder_escapes::GitFolderProblem;

#[derive(Debug, Error)]
pub enum RepositoryReadError {
    #[error(transparent)]
    Path(#[from] RepositoryPathProblem),
    #[error(transparent)]
    GitFolder(#[from] GitFolderProblem),
    #[error("this runner has no copy of the repository")]
    NoCopy,
    #[error("the branch {0} is not on this runner")]
    UnknownBranch(String),
    #[error("{0:?} is not a folder on this branch")]
    NotAFolder(String),
    #[error("{0} is not on this branch")]
    NotFound(String),
    #[error("{0} is a folder, not a file")]
    NotAFile(String),
    #[error("could not start git: {0}")]
    StartGit(#[source] io::Error),
    #[error("could not read the file: {0}")]
    ReadFile(#[source] io::Error),
    #[error("git {arguments} failed: {output}")]
    GitFailed { arguments: String, output: String },
    #[error("git gave an answer that cannot be read: {0}")]
    UnreadableAnswer(String),
    #[error("git gave a file size that cannot be read: {0}")]
    UnreadableSize(#[from] ParseIntError),
}
