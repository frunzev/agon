mod document_diff;
mod hidden_characters;
mod image_dimensions;
mod saved_size;
mod secret_hiding;
mod terminal_screen;
mod terminal_sequences;
mod terminal_shifts;

pub use document_diff::{DiffLine, diff_lines};
pub use hidden_characters::{
    is_hidden_character, write_out_hidden_characters,
};
pub use image_dimensions::{ImageDimensions, read_image_dimensions};
pub use saved_size::measure_saved;
pub use secret_hiding::hide_secrets;
pub use terminal_screen::{
    MAXIMUM_KEPT_LINES, TerminalCursor, TerminalScreen, TerminalSize,
};
pub use terminal_sequences::{EraseScope, SequenceReader, TerminalAction};
