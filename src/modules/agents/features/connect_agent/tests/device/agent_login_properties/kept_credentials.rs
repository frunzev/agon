use std::fs;
use std::path::Path;

use agon_modules::agents::{
    AgentCredential, AgentCredentialKind, AgentCredentials,
};
use proptest::test_runner::TestCaseError;
use serde_json::Value;

use crate::connect_agent::device::agent_login_properties::credential_folders::{
    NodeFolder, create_node_folder, find_credential_file, open_credentials,
    open_store,
};
use crate::support::property_failure::fail;

pub struct KeptCredentialFolder {
    pub folder: NodeFolder,
    pub credentials: AgentCredentials,
}

pub fn save_credential(
    folder: &Path,
    credential: &AgentCredential,
) -> Result<(), TestCaseError> {
    let encoded = credential.encode().map_err(fail)?;
    open_store(folder)
        .save_agent_credential(&encoded)
        .map_err(fail)
}

pub fn keep_in_new_folder(
    credential: &AgentCredential,
) -> Result<KeptCredentialFolder, TestCaseError> {
    let folder = create_node_folder()?;
    save_credential(&folder.path, credential)?;
    let credentials = open_credentials(&folder.path)?;
    Ok(KeptCredentialFolder {
        folder,
        credentials,
    })
}

pub fn keep_secret_in_new_folder(
    kind: AgentCredentialKind,
    secret: &str,
) -> Result<KeptCredentialFolder, TestCaseError> {
    let credential = AgentCredential::new(kind, secret).map_err(fail)?;
    keep_in_new_folder(&credential)
}

pub fn read_stored_credential(folder: &Path) -> Result<Value, TestCaseError> {
    let file_text =
        fs::read_to_string(find_credential_file(folder)).map_err(fail)?;
    serde_json::from_str(&file_text).map_err(fail)
}
