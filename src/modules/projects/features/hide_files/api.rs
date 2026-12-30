mod rules;

#[cfg(feature = "device")]
mod device;
#[cfg(feature = "server")]
mod server;

#[cfg(feature = "device")]
pub use device::{
    PROTECTED_FILES_COMMAND_NAMES, handle_protected_files_command,
};
#[cfg(feature = "server")]
pub use server::{answer_requests, find_workspace_protected_files};

pub use rules::{
    FORBIDDEN_PATTERN_CHARACTERS, MAXIMUM_PATTERN_COUNT,
    MAXIMUM_PATTERN_LENGTH, ProtectedPatternProblem, validate_protected_files,
    validate_protected_pattern,
};
