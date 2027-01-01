use std::fs;
use std::io::ErrorKind;
use std::path::Path;

use agon_shared::ids::DeviceId;

use super::folder_problem::FolderProblem;
use super::local_folder_checks::{
    CheckedFolder, check_local_folder, require_folder,
};
use crate::devices::NodeError;
use crate::projects::shared::{
    normalize_local_folder_path, validate_new_folder_name,
};

pub(crate) fn create_local_folder(
    device_id: &DeviceId,
    parent: &str,
    name: &str,
) -> Result<CheckedFolder, NodeError> {
    validate_new_folder_name(name)?;
    let parent_path = normalize_local_folder_path(parent)?;
    require_folder(&parent_path)?;

    let folder = Path::new(&parent_path).join(name);
    let folder_path = folder.display().to_string();
    fs::create_dir(&folder).map_err(|error| {
        if error.kind() == ErrorKind::AlreadyExists {
            return FolderProblem::Exists(folder_path.clone()).into();
        }
        NodeError::Storage(error)
    })?;

    check_local_folder(device_id, &folder_path)
}
