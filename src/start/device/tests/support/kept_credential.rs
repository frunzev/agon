use std::fs;
use std::path::Path;

use agon_modules::devices::{
    EncryptedFileIdentityStore, FileIdentityStore, IdentityStore,
    detect_secure_hardware,
};
use serde_json::Value;

use crate::support::error_description::describe;

pub const PLAIN_CREDENTIAL_FILE_NAME: &str = "agent-credential.key";
const PLAIN_IDENTITY_FILE_NAME: &str = "device-identity.key";
const SEALED_IDENTITY_FILE_NAME: &str = "device-identity.sealed";
const HARDWARE_KEY_FILE_NAME: &str = "hardware-key.handle";

fn open_store(data_folder: &Path) -> Result<Box<dyn IdentityStore>, String> {
    let Some(hardware) = detect_secure_hardware() else {
        let plain_path = data_folder.join(PLAIN_IDENTITY_FILE_NAME);
        return Ok(Box::new(FileIdentityStore::new(plain_path)));
    };
    let key_handle = fs::read(data_folder.join(HARDWARE_KEY_FILE_NAME))
        .map_err(describe)?;
    let store_key =
        hardware.derive_store_key(&key_handle).map_err(describe)?;
    let sealed_path = data_folder.join(SEALED_IDENTITY_FILE_NAME);
    let store =
        EncryptedFileIdentityStore::new(sealed_path, store_key.as_slice())
            .map_err(describe)?;
    Ok(Box::new(store))
}

pub fn read_kept_secret(data_folder: &Path) -> Result<String, String> {
    let kept_bytes = open_store(data_folder)?
        .load_agent_credential()
        .map_err(describe)?
        .ok_or("no credential is kept")?;
    let kept: Value = serde_json::from_slice(&kept_bytes).map_err(describe)?;
    let secret = kept["secret"].as_str().ok_or("the secret is missing")?;
    Ok(secret.to_owned())
}
