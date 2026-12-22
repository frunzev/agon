use serde_json::{Value, json};

use crate::support::replies::handle_bytes;

pub fn ask_to_host(workspace_name: &str) -> Value {
    let command = json!({
        "command": "create_hosted_account",
        "workspace_name": workspace_name,
        "device_name": "main-mac",
        "role": "client",
    });
    handle_bytes(command.to_string().as_bytes())
}
