#[cfg(feature = "device")]
mod device;

#[cfg(feature = "device")]
pub use device::{
    CONFIRM_COMMAND_NAMES, ConfirmCommand, Fact, describe_facts,
    handle_confirm_command,
};
