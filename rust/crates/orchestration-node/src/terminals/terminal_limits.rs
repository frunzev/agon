use orchestration_core::terminal_screen::TerminalSize;

use crate::live_link_messages::TerminalRequest;
use crate::node_error::NodeError;

pub(crate) const WAITING_OUTPUT_LIMIT: usize = 64;
pub const LONGEST_TYPED_TEXT: usize = 64 * 1024;
pub const LARGEST_TERMINAL_SIDE: u16 = 1000;

pub(crate) fn check_terminal_request(
    request: &TerminalRequest,
) -> Result<(), NodeError> {
    match request {
        TerminalRequest::TypeKeys { keys }
            if keys.len() > LONGEST_TYPED_TEXT =>
        {
            Err(NodeError::TypedTextTooLong)
        }
        TerminalRequest::TypeKeys { .. } => Ok(()),
        TerminalRequest::Resize { size } => check_terminal_size(*size),
    }
}

pub fn check_terminal_size(size: TerminalSize) -> Result<(), NodeError> {
    let allowed_sides = 1..=LARGEST_TERMINAL_SIDE;
    let is_allowed = allowed_sides.contains(&size.columns)
        && allowed_sides.contains(&size.rows);
    if !is_allowed {
        return Err(NodeError::InvalidTerminalSize);
    }
    Ok(())
}
