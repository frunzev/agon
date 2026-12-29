use orchestration_api::accounts::SealedWorkspaceKey;
use orchestration_core::device::Device;
use orchestration_core::identifiers::{DeviceId, WorkspaceId};

use crate::error::ServerError;
use crate::stored_state::StoredState;

pub fn is_workspace_member(
    state: &StoredState,
    device_id: &DeviceId,
    workspace_id: WorkspaceId,
) -> bool {
    state
        .devices
        .get(device_id)
        .is_some_and(|device| device.workspaces.contains(&workspace_id))
}

pub fn require_workspace_member(
    state: &StoredState,
    device_id: &DeviceId,
    workspace_id: WorkspaceId,
) -> Result<(), ServerError> {
    if is_workspace_member(state, device_id, workspace_id) {
        return Ok(());
    }
    Err(ServerError::Forbidden(
        "the device is not in that workspace",
    ))
}

pub fn require_every_workspace<'ids>(
    state: &StoredState,
    device_id: &DeviceId,
    workspace_ids: impl IntoIterator<Item = &'ids WorkspaceId>,
) -> Result<(), ServerError> {
    for workspace_id in workspace_ids {
        require_workspace_member(state, device_id, *workspace_id)?;
    }
    Ok(())
}

pub fn require_device_access(
    state: &StoredState,
    caller_id: &DeviceId,
    device: &Device,
) -> Result<(), ServerError> {
    if *caller_id == device.id {
        return Ok(());
    }
    let is_let_in_by_caller = device.approved_by.as_ref() == Some(caller_id);
    if device.workspaces.is_empty()
        && !is_let_in_by_caller
        && require_whole_account(state, caller_id).is_err()
    {
        return Err(ServerError::Forbidden(
            "a device of no workspace is used only by a device of every \
             workspace or by the one that paired it",
        ));
    }
    require_every_workspace(state, caller_id, &device.workspaces)
}

pub fn require_whole_account(
    state: &StoredState,
    device_id: &DeviceId,
) -> Result<(), ServerError> {
    let used_workspaces = list_used_workspaces(state);
    if used_workspaces.is_empty() {
        return Err(ServerError::Forbidden("the device is in no workspace"));
    }
    require_every_workspace(state, device_id, &used_workspaces)
}

pub fn list_used_workspaces(state: &StoredState) -> Vec<WorkspaceId> {
    let mut used_workspaces = Vec::new();
    for workspace_id in state.workspaces.keys() {
        let is_used = state.devices.values().any(|device| {
            !device.revoked && device.workspaces.contains(workspace_id)
        });
        if is_used {
            used_workspaces.push(*workspace_id);
        }
    }
    used_workspaces
}

pub fn grant_workspace(
    state: &mut StoredState,
    device_id: &DeviceId,
    sealed_key: &SealedWorkspaceKey,
) -> Result<(), ServerError> {
    if !state.workspaces.contains_key(&sealed_key.workspace_id) {
        return Err(ServerError::NotFound("the workspace"));
    }
    let device = state
        .devices
        .get_mut(device_id)
        .ok_or(ServerError::NotFound("the device"))?;
    join_workspace(device, sealed_key);
    store_workspace_key(state, device_id, sealed_key);
    Ok(())
}

pub fn join_workspace(device: &mut Device, sealed_key: &SealedWorkspaceKey) {
    let workspace_id = sealed_key.workspace_id;
    if !device.workspaces.contains(&workspace_id) {
        device.workspaces.push(workspace_id);
    }
    let proof = sealed_key.membership_proof.clone();
    device.workspace_proofs.insert(workspace_id, proof);
}

pub fn store_workspace_key(
    state: &mut StoredState,
    device_id: &DeviceId,
    sealed_key: &SealedWorkspaceKey,
) {
    let sealed_keys =
        state.workspace_keys.entry(device_id.clone()).or_default();
    sealed_keys.retain(|kept| kept.workspace_id != sealed_key.workspace_id);
    sealed_keys.push(sealed_key.clone());
}

pub fn withdraw_workspace(device: &mut Device, workspace_id: WorkspaceId) {
    device
        .workspaces
        .retain(|member_of| *member_of != workspace_id);
    device.workspace_proofs.remove(&workspace_id);
}

pub fn forget_workspace_key(
    state: &mut StoredState,
    device_id: &DeviceId,
    workspace_id: WorkspaceId,
) {
    if let Some(sealed_keys) = state.workspace_keys.get_mut(device_id) {
        sealed_keys.retain(|sealed| sealed.workspace_id != workspace_id);
    }
}
