use std::fs;
use std::path::Path;

use orchestration_api::accounts::AccountView;
use orchestration_node::content_sealing::WorkspaceKeyring;
use orchestration_node::identity_store::{FileIdentityStore, IdentityStore};
use serde_json::Value;

use super::error_description::describe;

const ACCOUNT_FILE_NAME: &str = "account.json";
const IDENTITY_FILE_NAME: &str = "device-identity.key";
const STATE_FILE_NAME: &str = "state.json";

pub fn copy_kept_keys(data_folder: &Path) -> Result<WorkspaceKeyring, String> {
    let store = FileIdentityStore::new(data_folder.join(IDENTITY_FILE_NAME));
    let identity = store
        .load_identity()
        .map_err(describe)?
        .ok_or("the device has no identity")?;
    let account_bytes =
        fs::read(data_folder.join(ACCOUNT_FILE_NAME)).map_err(describe)?;
    let account: AccountView =
        serde_json::from_slice(&account_bytes).map_err(describe)?;
    WorkspaceKeyring::open_sealed_keys(
        &identity,
        &account.sealed_workspace_keys,
    )
    .map_err(describe)
}

pub fn read_state_file(server_folder: &Path) -> Result<Value, String> {
    let state_bytes =
        fs::read(server_folder.join(STATE_FILE_NAME)).map_err(describe)?;
    serde_json::from_slice(&state_bytes).map_err(describe)
}

pub fn list_stored_details(
    server_folder: &Path,
) -> Result<Vec<String>, String> {
    let state = read_state_file(server_folder)?;
    let tasks = state["tasks"].as_object().ok_or("no tasks are stored")?;
    let mut stored_details = Vec::new();
    for task in tasks.values() {
        let details = task["details"].as_str().ok_or("a task is empty")?;
        stored_details.push(details.to_owned());
    }
    Ok(stored_details)
}

pub fn is_key_change_asked(server_folder: &Path) -> Result<bool, String> {
    let state = read_state_file(server_folder)?;
    let asked = state["workspaces_needing_new_key"].as_array();
    Ok(asked.is_some_and(|workspace_ids| !workspace_ids.is_empty()))
}

pub fn list_opened(
    keyring: &WorkspaceKeyring,
    stored_details: &[String],
) -> Vec<String> {
    let mut opened = Vec::new();
    for details in stored_details {
        if let Ok(text) = keyring.open_text(details) {
            opened.push(text);
        }
    }
    opened.sort();
    opened
}
