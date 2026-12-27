use std::path::Path;

use orchestration_core::identifiers::DeviceId;
use orchestration_hub::cached_clones::list_cached_repositories;
use orchestration_hub::repository_reading::is_real_directory;
use orchestration_hub::workspace_mounts::GIT_DIRECTORY_NAME;

use super::file_host::read_repository_copy;
use super::file_readers::check_reader_access;
use super::repository_copies::find_own_folder;
use crate::live_link_messages::{FileAnswer, FileRequest};
use crate::node::DeviceSession;
use crate::node_error::NodeError;

pub(crate) fn holds_own_copy(
    cache_root: &Path,
    device_id: &DeviceId,
    address: &str,
) -> Result<bool, NodeError> {
    let own_folder = find_own_folder(device_id, address)?;
    let is_own_folder = own_folder
        .is_some_and(|path| is_real_directory(&path.join(GIT_DIRECTORY_NAME)));
    if is_own_folder {
        return Ok(true);
    }
    let cached_addresses = list_cached_repositories(cache_root)?;
    let holds_copy = cached_addresses.iter().any(|cached| cached == address);
    Ok(holds_copy)
}

pub(crate) async fn read_own_copy(
    session: &DeviceSession,
    cache_root: &Path,
    request: FileRequest,
) -> Result<FileAnswer, NodeError> {
    let client = session.client();
    let devices = session.list_devices().await?;
    let projects = client.list_projects().await?;
    let this_device_id = &session.account.device.id;
    let this_device = devices
        .iter()
        .find(|device| &device.id == this_device_id)
        .ok_or(NodeError::UntrustedFileReader)?;
    let repository = request.repository();
    check_reader_access(this_device, this_device, &projects, repository)?;
    read_repository_copy(session, &projects, cache_root, request).await
}
