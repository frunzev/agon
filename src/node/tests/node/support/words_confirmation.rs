use serde_json::{Value, json};

pub fn confirm_words_of(join_status: &Value) -> Value {
    json!({
        "command": "confirm_join_words",
        "fingerprint_words": join_status["fingerprint_words"],
    })
}
