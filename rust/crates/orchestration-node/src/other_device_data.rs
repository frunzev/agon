use std::ffi::OsString;
use std::fs;
use std::path::Path;

use uuid::Uuid;

use crate::data_folder_claim::LOCK_FILE_NAME;
use crate::device_files::{
    ACCOUNT_FILE_NAME, HARDWARE_KEY_FILE_NAME, SEALED_IDENTITY_FILE_NAME,
};
use crate::identity_store::{IdentityStore, IdentityStoreError};
use crate::node_configuration::{NodeConfiguration, OtherDeviceDataChoice};
use crate::node_error::NodeError;

const SET_ASIDE_FOLDER_START: &str = "from-another-device-";
const NAMES_MOVED_LAST: [&str; 3] = [
    SEALED_IDENTITY_FILE_NAME,
    HARDWARE_KEY_FILE_NAME,
    ACCOUNT_FILE_NAME,
];

pub(crate) fn is_data_of_another_device(
    data_directory: &Path,
    secrets: &dyn IdentityStore,
) -> bool {
    let has_account = data_directory.join(ACCOUNT_FILE_NAME).exists();
    let refusal = match secrets.load_identity() {
        Ok(Some(_)) => return false,
        Ok(None) if has_account => return true,
        Ok(None) => secrets.load_peer_secret().err(),
        Err(problem) => Some(problem),
    };
    matches!(refusal, Some(IdentityStoreError::WrongStoreKey))
}

pub(crate) fn set_aside_if_told(
    configuration: &NodeConfiguration,
) -> Result<(), NodeError> {
    match configuration.other_device_data {
        OtherDeviceDataChoice::Refuse => Err(NodeError::OtherDeviceData),
        OtherDeviceDataChoice::SetAside => {
            move_into_own_folder(&configuration.data_directory)
        }
    }
}

fn move_into_own_folder(data_directory: &Path) -> Result<(), NodeError> {
    let moved_names = list_names_in_moving_order(data_directory)?;
    let folder_name = format!("{SET_ASIDE_FOLDER_START}{}", Uuid::new_v4());
    let own_folder = data_directory.join(folder_name);
    fs::create_dir(&own_folder)?;

    for name in moved_names {
        fs::rename(data_directory.join(&name), own_folder.join(&name))?;
    }
    Ok(())
}

fn list_names_in_moving_order(
    data_directory: &Path,
) -> Result<Vec<OsString>, NodeError> {
    let mut moving_order = Vec::new();
    for entry in fs::read_dir(data_directory)? {
        let name = entry?.file_name();
        let is_moved_last = NAMES_MOVED_LAST.iter().any(|last| name == *last);
        let is_lock_file = name == LOCK_FILE_NAME;
        if !is_moved_last && !is_lock_file {
            moving_order.push(name);
        }
    }

    for name in NAMES_MOVED_LAST {
        if data_directory.join(name).exists() {
            moving_order.push(name.into());
        }
    }
    Ok(moving_order)
}
