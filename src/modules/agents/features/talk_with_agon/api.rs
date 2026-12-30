#[cfg(feature = "device")]
mod device;

#[cfg(feature = "device")]
pub use device::{AGON_CHAT_COMMAND_NAMES, handle_agon_chat_command};
