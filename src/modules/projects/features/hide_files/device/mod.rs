mod protected_files_commands;
mod protected_files_routes;

pub use protected_files_commands::{
    PROTECTED_FILES_COMMAND_NAMES, handle_protected_files_command,
};
