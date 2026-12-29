use std::sync::Arc;

use agon_shared::answering::{
    Change, PathValue, ServerError, SignedRequest, parse_json_body,
};
use agon_shared::ids::{DeviceId, WorkspaceId};
use agon_shared::wire::ChangeTopic;
use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;

use super::last_clients::refuse_last_client;
use super::workspace_keys::{
    ask_for_new_keys, grant_workspace, holds_generation, refuse_older_key,
    require_current_key,
};
use crate::features::choose_devices::AddWorkspaceDeviceRequest;
use crate::shared::{
    WorkspaceNeighbours, WorkspaceServer, is_workspace_member, name_member,
    name_workspace, require_device_access, require_workspace_member,
};

pub async fn add_workspace_device<Server: WorkspaceServer>(
    State(server): State<Arc<Server>>,
    PathValue(workspace_id): PathValue<WorkspaceId>,
    request: SignedRequest,
) -> Result<Json<<Server::State as WorkspaceNeighbours>::DeviceView>, ServerError>
{
    let add_request: AddWorkspaceDeviceRequest =
        parse_json_body(&request.body)?;
    let caller_id = &request.caller.device_id;
    if &add_request.device_id != caller_id {
        request.caller.require_client()?;
    }
    let device = server.apply(caller_id, |state, _now| {
        add_member(state, caller_id, workspace_id, &add_request)
    })?;
    Ok(Json(device))
}

pub async fn remove_workspace_device<Server: WorkspaceServer>(
    State(server): State<Arc<Server>>,
    PathValue((workspace_id, member_id)): PathValue<(WorkspaceId, DeviceId)>,
    request: SignedRequest,
) -> Result<StatusCode, ServerError> {
    request.caller.require_client()?;
    let caller_id = &request.caller.device_id;
    server.apply(caller_id, |state, _now| {
        remove_member(state, caller_id, workspace_id, &member_id)
    })?;
    Ok(StatusCode::NO_CONTENT)
}

fn add_member<Neighbours: WorkspaceNeighbours>(
    state: &mut Neighbours,
    caller_id: &DeviceId,
    workspace_id: WorkspaceId,
    request: &AddWorkspaceDeviceRequest,
) -> Result<Change<Neighbours::DeviceView>, ServerError> {
    require_workspace_member(state, caller_id, workspace_id)?;
    let sealed_key = &request.sealed_workspace_key;
    if sealed_key.workspace_id != workspace_id {
        return Err(ServerError::Invalid(
            "the sealed key belongs to another workspace".to_owned(),
        ));
    }
    let device_id = &request.device_id;
    let device = state
        .find_member(device_id)
        .ok_or(ServerError::NotFound("the device"))?;
    if device.is_revoked {
        return Err(ServerError::Conflict("the device is revoked".to_owned()));
    }
    let is_own_renewal = device_id == caller_id;
    if !is_own_renewal
        && is_workspace_member(state, device_id, workspace_id)
        && holds_generation(state, device_id, sealed_key)
    {
        return Err(ServerError::Conflict(
            "the device is already in the workspace".to_owned(),
        ));
    }
    require_device_access(state, caller_id, device_id)?;

    if is_own_renewal {
        refuse_older_key(state, caller_id, sealed_key)?;
    } else {
        require_current_key(state, sealed_key)?;
    }
    grant_workspace(state, device_id, sealed_key)?;
    let event_text = format!(
        "Added {} to workspace {}",
        name_member(state, device_id),
        name_workspace(state, workspace_id)
    );
    Ok(Change::recorded(
        state.show_device(device_id)?,
        ChangeTopic::Workspaces,
        event_text,
    ))
}

fn remove_member(
    state: &mut impl WorkspaceNeighbours,
    caller_id: &DeviceId,
    workspace_id: WorkspaceId,
    member_id: &DeviceId,
) -> Result<Change<()>, ServerError> {
    require_workspace_member(state, caller_id, workspace_id)?;
    state.refuse_server_keeper(member_id)?;
    refuse_last_client(state, member_id, workspace_id)?;
    if !is_workspace_member(state, member_id, workspace_id) {
        return Err(ServerError::NotFound("the workspace member"));
    }
    state.let_out(member_id, workspace_id);
    state
        .workspace_book_mut()
        .forget_key(member_id, workspace_id);
    ask_for_new_keys(state, &[workspace_id]);
    let event_text = format!(
        "Removed {} from workspace {}",
        name_member(state, member_id),
        name_workspace(state, workspace_id)
    );
    Ok(Change::recorded((), ChangeTopic::Workspaces, event_text))
}
