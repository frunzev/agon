mod cut_characters;
mod slugs;
mod terminal_text;
mod text_shortening;
mod utf8_chunks;

pub use cut_characters::mend_cut_json_characters;
pub use slugs::{MAXIMUM_SLUG_LENGTH, slugify};
pub use terminal_text::strip_terminal_control_sequences;
pub use text_shortening::{
    shorten_keeping_the_end, shorten_to_characters, shorten_within_characters,
};
pub use utf8_chunks::drain_complete_text;
