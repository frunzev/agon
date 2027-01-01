mod change_applying;
mod change_judging;
mod commit_following;
mod copy_staging;
mod file_writing;
mod plain_git;
mod project_packing;
mod received_objects;
mod repository_copy;
mod rescued_machine;
mod rules;
mod sandbox_knowledge;
mod sandbox_project;
mod tree_comparing;
mod version_merging;

use std::io;

use agon_shared::git::GitError;
use thiserror::Error;
use tokio::task::JoinError;

pub use repository_copy::{LeftOutChange, describe_left_out_change};
pub use rescued_machine::RescuedMachine;
pub use rules::{
    ChangedEntry, EntryFacts, EntryRefusal, FolderChanges, FolderPair,
    TreeEntry, find_refusal, is_object_name, read_folder_changes,
    read_tree_entries, stays_in_project,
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
    #[error("more came back from the sandbox than this computer takes")]
    TooMuch,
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
