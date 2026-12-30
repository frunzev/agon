use serde_json::Value;

pub fn read_text(value: &Value, pointer: &str) -> Result<String, String> {
    let found = value.pointer(pointer).and_then(Value::as_str);
    let text = found.ok_or_else(|| format!("{pointer} is missing"))?;
    Ok(text.to_owned())
}
