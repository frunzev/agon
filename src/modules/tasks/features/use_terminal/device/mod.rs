#[cfg(feature = "runner")]
mod task_mounts;

#[cfg(feature = "runner")]
mod runner_terminal_access;
#[cfg(feature = "runner")]
mod task_shell_guard;
mod terminal_access;
mod terminal_commands;
mod terminal_connect;
#[cfg(feature = "runner")]
mod terminal_host;
mod terminals;

#[cfg(feature = "runner")]
pub use runner_terminal_access::{check_terminal_client, check_terminal_peer};
pub use terminal_commands::{TERMINAL_COMMAND_NAMES, handle_terminal_command};
#[cfg(feature = "runner")]
pub use terminal_host::serve_terminal;
pub use terminals::{
    LARGEST_TERMINAL_SIDE, LONGEST_TYPED_TEXT, NodeTerminals,
    TerminalChannels, TerminalFarEnd, TerminalId, check_terminal_size,
    create_terminal_channels,
};
#[cfg(feature = "runner")]
pub use terminals::{ShellSurroundings, check_terminal_request, refuse_shell};

#[cfg(feature = "runner")]
pub use task_mounts::find_task_mounts;
