mod device;
#[cfg(feature = "server")]
mod server;

pub use device::{GIT_CEILING_VARIABLE, name_git_ceiling};
#[cfg(feature = "device")]
pub use device::{PROJECT_COMMAND_NAMES, handle_project_command};
#[cfg(feature = "server")]
pub use server::answer_requests;
