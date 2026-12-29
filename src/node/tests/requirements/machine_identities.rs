use std::fs;
use std::path::{Path, PathBuf};

use orchestration_node::node::Node;
use orchestration_node::node_configuration::NodeConfiguration;
use orchestration_security::identity::DeviceIdentity;
use serde_json::json;
use tempfile::TempDir;

use crate::fleet_text::describe;

const PLAIN_IDENTITY_FILE_NAME: &str = "device-identity.key";
const SEALED_IDENTITY_FILE_NAME: &str = "device-identity.sealed";
const HARDWARE_KEY_FILE_NAME: &str = "hardware-key.handle";
const KEY_FILE_NAMES: [&str; 3] = [
    PLAIN_IDENTITY_FILE_NAME,
    SEALED_IDENTITY_FILE_NAME,
    HARDWARE_KEY_FILE_NAME,
];

pub fn read_device_identity(
    data_folder: &Path,
) -> Result<DeviceIdentity, String> {
    let copy = TempDir::new().map_err(describe)?;
    for file_name in KEY_FILE_NAMES {
        let key_file = data_folder.join(file_name);
        if key_file.exists() {
            let copied_file = copy.path().join(file_name);
            fs::copy(key_file, copied_file).map_err(describe)?;
        }
    }

    let settings = json!({
        "data_directory": copy.path(),
        "machine_identity": { "named": copy.path() },
        "identity_store": "hardware_or_file",
        "link_network": "this_computer",
        "runner": "off",
    });
    let configuration = NodeConfiguration::from_json(&settings.to_string())
        .map_err(describe)?;
    let node = Node::open(&configuration).map_err(describe)?;
    let identity = node.find_identity().map_err(describe)?;
    let identity = identity.ok_or("the machine has no identity")?;
    let secret = identity.secret_bytes();
    DeviceIdentity::from_secret_bytes(secret.as_slice()).map_err(describe)
}

pub fn find_identity_file(data_folder: &Path) -> Result<PathBuf, String> {
    for file_name in [SEALED_IDENTITY_FILE_NAME, PLAIN_IDENTITY_FILE_NAME] {
        let identity_file = data_folder.join(file_name);
        if identity_file.exists() {
            return Ok(identity_file);
        }
    }
    Err("the machine has no identity file".to_owned())
}
