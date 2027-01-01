mod change_applying;
mod copy_staging;
mod plain_git;
mod project_packing;
mod repository_copy;
mod rules;
mod sandbox_project;

use std::io;

use agon_shared::git::GitError;
use thiserror::Error;
use tokio::task::JoinError;

pub use repository_copy::{LeftOutChange, describe_left_out_change};
pub use rules::{
    ChangedEntry, EntryFacts, EntryRefusal, TreeEntry, find_refusal,
    is_object_name, read_changed_entries, read_tree_entries, stays_in_project,
};
pub use sandbox_project::SandboxProject;

#[derive(Debug, Error)]
pub enum SandboxCopyError {
    #[error("the project could not be copied into the sandbox: {0}")]
    NotSent(#[source] io::Error),
    #[error("the project could not be packed for the sandbox")]
    NotPacked,
    #[error("the changes could not be brought back from the sandbox: {0}")]
    NotReturned(#[source] io::Error),
    #[error("the changes that came back from the sandbox are damaged")]
    Damaged,
    #[error("a changed file has a name that cannot be read")]
    UnreadableName,
    #[error("the copy of the project could not be handled: {0}")]
    File(#[from] io::Error),
    #[error(transparent)]
    Git(GitError),
    #[error("the copying stopped unexpectedly: {0}")]
    Task(#[from] JoinError),
}

impl From<GitError> for SandboxCopyError {
    fn from(problem: GitError) -> Self {
        Self::Git(problem)
    }
}
