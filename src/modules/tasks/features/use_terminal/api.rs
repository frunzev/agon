#[cfg(feature = "device")]
mod device;

#[cfg(feature = "device")]
pub use device::{
    LARGEST_TERMINAL_SIDE, LONGEST_TYPED_TEXT, NodeTerminals,
    TERMINAL_COMMAND_NAMES, TerminalChannels, TerminalFarEnd, TerminalId,
    check_terminal_size, create_terminal_channels, handle_terminal_command,
};
#[cfg(all(feature = "device", feature = "runner"))]
pub use device::{
    ShellSurroundings, check_terminal_client, check_terminal_peer,
    check_terminal_request, refuse_shell, serve_terminal,
};

#[cfg(all(feature = "device", feature = "runner"))]
pub use device::find_task_mounts;
