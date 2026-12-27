use orchestration_core::device::Device;
use orchestration_core::identifiers::{DeviceId, WorkspaceId};
use orchestration_core::peer_address::ENDPOINT_PUBLIC_KEY_LENGTH;
use orchestration_core::workspace::Project;

use crate::device_roles::can_decide_approvals;
use crate::live_link_messages::RepositoryReference;
use crate::node_error::NodeError;
use crate::peer_trust::find_devices_with_peer_key;

pub fn check_file_reader(
    devices: &[Device],
    runner_id: &DeviceId,
    projects: &[Project],
    reader_key: &[u8; ENDPOINT_PUBLIC_KEY_LENGTH],
    repository: &RepositoryReference,
) -> Result<(), NodeError> {
    let runner = devices
        .iter()
        .find(|device| &device.id == runner_id)
        .ok_or(NodeError::UntrustedFileReader)?;
    for reader in find_devices_with_peer_key(devices, reader_key) {
        let verdict =
            check_reader_access(runner, reader, projects, repository);
        if !matches!(verdict, Err(NodeError::UntrustedFileReader)) {
            return verdict;
        }
    }
    Err(NodeError::UntrustedFileReader)
}

pub fn check_reader_access(
    runner: &Device,
    reader: &Device,
    projects: &[Project],
    repository: &RepositoryReference,
) -> Result<(), NodeError> {
    let project = projects
        .iter()
        .find(|project| project.id == repository.project_id)
        .ok_or(NodeError::UntrustedFileReader)?;
    let holds_workspace = runner.workspaces.contains(&project.workspace_id);
    if !holds_workspace || !is_trusted_client(reader, project.workspace_id) {
        return Err(NodeError::UntrustedFileReader);
    }

    let holds_repository = project
        .repositories
        .iter()
        .any(|listed| listed.address == repository.address);
    if !holds_repository {
        let address = repository.address.clone();
        return Err(NodeError::RepositoryOutsideProject(address));
    }
    Ok(())
}

pub(crate) fn is_trusted_client(
    device: &Device,
    workspace_id: WorkspaceId,
) -> bool {
    !device.revoked
        && can_decide_approvals(device.role)
        && device.workspaces.contains(&workspace_id)
}
