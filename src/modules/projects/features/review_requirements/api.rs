#[cfg(feature = "device")]
mod device;
#[cfg(feature = "server")]
mod server;

#[cfg(feature = "device")]
pub use device::{
    REQUIREMENT_REVIEW_COMMAND_NAMES, handle_requirement_review_command,
};
#[cfg(feature = "server")]
pub use server::answer_requests;
