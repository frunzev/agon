#[cfg(feature = "device")]
mod folder_git_start;
#[cfg(feature = "device")]
mod folder_problem;
mod git_ceiling;
#[cfg(feature = "device")]
mod local_folder_checks;
#[cfg(feature = "device")]
mod local_folder_creation;
#[cfg(feature = "device")]
mod project_commands;
#[cfg(feature = "device")]
mod project_saving;

#[cfg(feature = "device")]
pub use folder_problem::FolderProblem;
pub use git_ceiling::{GIT_CEILING_VARIABLE, name_git_ceiling};
#[cfg(feature = "device")]
pub use project_commands::{PROJECT_COMMAND_NAMES, handle_project_command};
