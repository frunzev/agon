use std::path::Path;

use serde_json::{Value, json};

pub const RUNNER_OFF: &str = "off";
pub const THIS_COMPUTER: &str = "this_computer";
const FILE_IDENTITY_STORE: &str = "file";

pub fn configure_runtime_node(data_directory: &Path) -> Value {
    json!({
        "data_directory": data_directory,
        "machine_identity": { "named": data_directory },
        "identity_store": FILE_IDENTITY_STORE,
        "link_network": THIS_COMPUTER,
        "runner": RUNNER_OFF,
    })
}
