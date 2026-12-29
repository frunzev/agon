use serde_json::Value;

pub use crate::error_description::describe;
pub use crate::json_text::read_text;
pub use crate::reply_success::read_success;

pub const LOG_OF_RUN: &str = "log";
pub const CHAT_OF_RUN: &str = "chat";

pub fn list_texts_in(run: &Value, part: &str) -> Vec<String> {
    let mut texts = Vec::new();
    for entry in run[part].as_array().into_iter().flatten() {
        texts.push(entry["text"].as_str().unwrap_or_default().to_owned());
    }
    texts
}

pub fn contains_text(bytes: &[u8], text: &str) -> bool {
    let text_bytes = text.as_bytes();
    bytes
        .windows(text_bytes.len())
        .any(|window| window == text_bytes)
}
