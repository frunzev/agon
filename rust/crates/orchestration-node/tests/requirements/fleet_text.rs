use std::fmt::Display;

use serde_json::Value;

pub fn describe(error: impl Display) -> String {
    error.to_string()
}

pub fn read_success(reply: &Value) -> Result<Value, String> {
    if let Some(success) = reply.get("ok") {
        return Ok(success.clone());
    }
    let message = reply.get("error").and_then(Value::as_str);
    Err(message
        .unwrap_or("the reply has neither ok nor error")
        .into())
}

pub fn read_text(value: &Value, pointer: &str) -> Result<String, String> {
    let found = value.pointer(pointer).and_then(Value::as_str);
    let text = found.ok_or_else(|| format!("{pointer} is missing"))?;
    Ok(text.to_owned())
}

pub fn contains_text(bytes: &[u8], text: &str) -> bool {
    let text_bytes = text.as_bytes();
    bytes
        .windows(text_bytes.len())
        .any(|window| window == text_bytes)
}
