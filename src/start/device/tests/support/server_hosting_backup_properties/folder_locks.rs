use std::fs::{self, Permissions};
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use serde_json::Value;

use crate::support::error_description::describe;
use crate::support::server_backups::start_server_backup;
use crate::support::server_hosting_backup_properties::hosted_files::hosted_server_directory;
use crate::support::test_device::TestDevice;

pub const READ_ONLY_FOLDER_MODE: u32 = 0o500;
pub const OPEN_FOLDER_MODE: u32 = 0o700;
const LOCKED_FOLDER_NAME: &str = "locked";

pub fn set_folder_mode(folder: &Path, mode: u32) -> Result<(), String> {
    fs::set_permissions(folder, Permissions::from_mode(mode)).map_err(describe)
}

#[derive(Debug)]
pub struct LockedBackupStart {
    pub refused: Result<Value, String>,
    pub unlocked: Result<(), String>,
}

pub fn start_backup_in_locked_data_folder(
    device: &TestDevice,
) -> Result<LockedBackupStart, String> {
    let data_directory = device.data_directory.path();
    fs::create_dir_all(hosted_server_directory(device)).map_err(describe)?;
    set_folder_mode(data_directory, READ_ONLY_FOLDER_MODE)?;
    let refused = start_server_backup(device);
    let unlocked = set_folder_mode(data_directory, OPEN_FOLDER_MODE);
    Ok(LockedBackupStart { refused, unlocked })
}

pub fn lock_server_folder(
    device: &TestDevice,
    file_name: &str,
) -> Result<PathBuf, String> {
    let locked_folder =
        hosted_server_directory(device).join(LOCKED_FOLDER_NAME);
    fs::create_dir_all(&locked_folder).map_err(describe)?;
    fs::write(locked_folder.join(file_name), file_name).map_err(describe)?;
    set_folder_mode(&locked_folder, READ_ONLY_FOLDER_MODE)?;
    Ok(locked_folder)
}
