use serde_json::Value;

pub fn read_run_chat_texts(run: &Value) -> Vec<String> {
    let messages = run["chat"].as_array().cloned().unwrap_or_default();
    let mut texts = Vec::new();
    for message in messages {
        if let Some(text) = message["text"].as_str() {
            texts.push(text.to_owned());
        }
    }
    texts
}
