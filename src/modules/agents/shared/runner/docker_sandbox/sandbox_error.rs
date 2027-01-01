use std::path::PathBuf;

use thiserror::Error;

#[derive(Clone, Debug, PartialEq, Eq, Error)]
pub enum SandboxError {
    #[error("this kind of sandbox is not supported yet")]
    KindNotSupported,
    #[error("the workspace {0:?} is not a plain absolute folder path")]
    UnsafeWorkspaceDirectory(PathBuf),
    #[error("the name {0:?} of the prepared sandbox is not valid")]
    InvalidImage(String),
    #[error("{0:?} is not a valid name of an environment variable")]
    InvalidVariable(String),
    #[error("the sandbox of this task is not open")]
    NotOpen,
}
