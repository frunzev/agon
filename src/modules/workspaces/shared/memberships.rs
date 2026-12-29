use agon_shared::answering::ServerError;
use agon_shared::ids::{DeviceId, WorkspaceId};

use super::workspace::Workspace;
use super::workspace_state::WorkspaceState;

pub fn is_workspace_member(
    state: &impl WorkspaceState,
    device_id: &DeviceId,
    workspace_id: WorkspaceId,
) -> bool {
    state
        .find_member(device_id)
        .is_some_and(|member| member.is_in(workspace_id))
}

pub fn require_workspace_member(
    state: &impl WorkspaceState,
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
    state: &impl WorkspaceState,
    device_id: &DeviceId,
    workspace_ids: impl IntoIterator<Item = &'ids WorkspaceId>,
) -> Result<(), ServerError> {
    for workspace_id in workspace_ids {
        require_workspace_member(state, device_id, *workspace_id)?;
    }
    Ok(())
}

pub fn require_device_access(
    state: &impl WorkspaceState,
    caller_id: &DeviceId,
    device_id: &DeviceId,
) -> Result<(), ServerError> {
    if caller_id == device_id {
        return Ok(());
    }
    let device = state
        .find_member(device_id)
        .ok_or(ServerError::NotFound("the device"))?;
    let is_let_in_by_caller = device.let_in_by == Some(caller_id);
    if device.workspaces.is_empty()
        && !is_let_in_by_caller
        && require_whole_account(state, caller_id).is_err()
    {
        return Err(ServerError::Forbidden(
            "a device of no workspace is used only by a device of every \
             workspace or by the one that paired it",
        ));
    }
    require_every_workspace(state, caller_id, device.workspaces)
}

pub fn require_whole_account(
    state: &impl WorkspaceState,
    device_id: &DeviceId,
) -> Result<(), ServerError> {
    let used_workspaces = list_used_workspaces(state);
    if used_workspaces.is_empty() {
        return Err(ServerError::Forbidden("the device is in no workspace"));
    }
    require_every_workspace(state, device_id, &used_workspaces)
}

pub fn list_used_workspaces(state: &impl WorkspaceState) -> Vec<WorkspaceId> {
    let members = state.list_members();
    state
        .workspace_book()
        .list()
        .map(|workspace| workspace.id)
        .filter(|workspace_id| {
            members.iter().any(|member| {
                !member.is_revoked && member.is_in(*workspace_id)
            })
        })
        .collect()
}

pub fn find_member_workspace_mut<'state>(
    state: &'state mut impl WorkspaceState,
    caller_id: &DeviceId,
    workspace_id: WorkspaceId,
) -> Result<&'state mut Workspace, ServerError> {
    require_workspace_member(state, caller_id, workspace_id)?;
    state
        .workspace_book_mut()
        .find_mut(workspace_id)
        .ok_or(ServerError::NotFound("the workspace"))
}

pub fn name_workspace(
    state: &impl WorkspaceState,
    workspace_id: WorkspaceId,
) -> String {
    state.workspace_book().find(workspace_id).map_or_else(
        || workspace_id.0.to_string(),
        |workspace| workspace.name.clone(),
    )
}

pub fn name_member(
    state: &impl WorkspaceState,
    device_id: &DeviceId,
) -> String {
    state.find_member(device_id).map_or_else(
        || device_id.0.clone(),
        |member| member.name.to_owned(),
    )
}
