pub use crate::error_description::describe;
pub use crate::json_text::read_text;
pub use crate::reply_success::read_success;

pub fn contains_text(bytes: &[u8], text: &str) -> bool {
    let text_bytes = text.as_bytes();
    bytes
        .windows(text_bytes.len())
        .any(|window| window == text_bytes)
}
