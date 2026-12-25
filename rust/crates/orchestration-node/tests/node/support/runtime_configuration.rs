use std::path::Path;

use serde_json::{Value, json};

pub const RUNNER_OFF: &str = "off";
const FILE_IDENTITY_STORE: &str = "file";

pub fn configure_runtime_node(
    data_directory: &Path,
    peer_relay: &str,
) -> Value {
    json!({
        "data_directory": data_directory,
        "machine_identity": { "named": data_directory },
        "identity_store": FILE_IDENTITY_STORE,
        "peer_relay": peer_relay,
        "runner": RUNNER_OFF,
    })
}
