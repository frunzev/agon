use serde_json::Value;

pub fn entry_names(reply: &Value) -> Vec<String> {
    let entries = reply["ok"]["entries"].as_array().cloned();
    entries
        .unwrap_or_default()
        .iter()
        .filter_map(|entry| entry["name"].as_str().map(str::to_owned))
        .collect()
}
