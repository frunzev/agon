#[cfg(feature = "device")]
mod device;
#[cfg(feature = "server")]
mod server;

#[cfg(feature = "device")]
pub use device::{
    APPROVAL_COMMAND_NAMES, describe_approval_action, handle_approval_command,
};
#[cfg(feature = "server")]
pub use server::{answer_requests, open_approval, require_step_holder};
