use orchestration_core::device::{Device, DeviceRole};
use orchestration_core::identifiers::{DeviceId, WorkspaceId};

use crate::device_registration::name_device;
use crate::error::ServerError;
use crate::stored_state::StoredState;
use crate::workspaces::name_workspace;

pub fn list_other_clients<'state>(
    state: &'state StoredState,
    device_id: &DeviceId,
) -> Vec<&'state Device> {
    let mut other_clients = Vec::new();
    for device in state.devices.values() {
        let is_client = !device.revoked && device.role != DeviceRole::Runner;
        if is_client && device.id != *device_id {
            other_clients.push(device);
        }
    }
    other_clients
}

pub fn refuse_last_client(
    state: &StoredState,
    device_id: &DeviceId,
    workspace_id: WorkspaceId,
) -> Result<(), ServerError> {
    let stays_open = list_other_clients(state, device_id)
        .iter()
        .any(|client| client.workspaces.contains(&workspace_id));
    if stays_open {
        return Ok(());
    }
    Err(ServerError::Conflict(format!(
        "{} is the only client in workspace {}; \
         add another client first, or delete the workspace",
        name_device(state, device_id),
        name_workspace(state, workspace_id)
    )))
}
