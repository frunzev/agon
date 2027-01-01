mod device;
#[cfg(feature = "server")]
mod server;

#[cfg(feature = "device")]
pub use device::{
    FolderProblem, PROJECT_COMMAND_NAMES, handle_project_command,
};
pub use device::{GIT_CEILING_VARIABLE, name_git_ceiling};
#[cfg(feature = "server")]
pub use server::answer_requests;
