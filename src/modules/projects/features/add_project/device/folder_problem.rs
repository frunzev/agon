use thiserror::Error;

#[derive(Clone, Debug, PartialEq, Eq, Error)]
pub enum FolderProblem {
    #[error("the folder {0} does not exist or this app cannot open it")]
    Missing(String),
    #[error("the folder {0} already exists, so choose another name or place")]
    Exists(String),
    #[error("the folder {0} is not a git repository")]
    NotGitRepository(String),
    #[error("the folder {0} has no branch checked out")]
    NoCheckedOutBranch(String),
    #[error("could not start git in the folder {folder}: {problem}")]
    GitNotStarted { folder: String, problem: String },
    #[error("the folder {0} is on another computer, so add it there")]
    OnAnotherDevice(String),
}
