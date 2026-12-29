mod open_terminals;
#[cfg(feature = "runner")]
mod shell_places;
#[cfg(feature = "runner")]
mod shell_sessions;
mod terminal_channels;
mod terminal_limits;

pub(crate) use open_terminals::{OpenTerminals, TerminalId};
#[cfg(feature = "runner")]
pub(crate) use shell_places::{ShellSurroundings, refuse_shell};
#[cfg(feature = "runner")]
pub(crate) use shell_sessions::ShellDesk;
pub(crate) use terminal_channels::{
    TerminalChannels, TerminalFarEnd, create_terminal_channels,
};
#[cfg(feature = "runner")]
pub(crate) use terminal_limits::check_terminal_request;
pub use terminal_limits::{
    LARGEST_TERMINAL_SIDE, LONGEST_TYPED_TEXT, check_terminal_size,
};

#[derive(Debug, Default)]
pub(crate) struct NodeTerminals {
    pub(crate) open: OpenTerminals,
    #[cfg(feature = "runner")]
    pub(crate) shells: ShellDesk,
}
