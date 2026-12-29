use orchestration_node::content_sealing::WorkspaceKeyring;
use serde_json::Value;

const UNREADABLE_PART: &str = "(unreadable)";
const SEALED_LOG_MARK: &str = "plain_log_entries";

pub fn make_names_plain(state: &mut Value, keyring: &WorkspaceKeyring) {
    match state {
        Value::String(text) => {
            let opened = keyring.open_names_within(text);
            if !opened.contains(UNREADABLE_PART) {
                *text = opened;
            }
        }
        Value::Array(values) => {
            for value in values {
                make_names_plain(value, keyring);
            }
        }
        Value::Object(fields) => {
            fields.remove(SEALED_LOG_MARK);
            for value in fields.values_mut() {
                make_names_plain(value, keyring);
            }
        }
        _ => {}
    }
}
