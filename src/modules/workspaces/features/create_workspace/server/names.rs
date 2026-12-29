use std::mem;
use std::sync::Arc;

use agon_shared::answering::{
    Change, PathValue, ServerError, SignedRequest, parse_json_body,
};
use agon_shared::ids::{DeviceId, WorkspaceId};
use agon_shared::names::validate_name;
use agon_shared::wire::ChangeTopic;
use axum::Json;
use axum::extract::State;

use crate::features::create_workspace::RenameWorkspaceRequest;
use crate::shared::{
    Workspace, WorkspaceServer, WorkspaceState, find_member_workspace_mut,
};

pub async fn rename_workspace<Server: WorkspaceServer>(
    State(server): State<Arc<Server>>,
    PathValue(workspace_id): PathValue<WorkspaceId>,
    request: SignedRequest,
) -> Result<Json<Workspace>, ServerError> {
    request.caller.require_client()?;
    let rename_request: RenameWorkspaceRequest =
        parse_json_body(&request.body)?;
    let caller_id = &request.caller.device_id;
    let workspace = server.apply(caller_id, |state, _now| {
        store_workspace_name(
            state,
            caller_id,
            workspace_id,
            &rename_request.name,
        )
    })?;
    Ok(Json(workspace))
}

fn store_workspace_name(
    state: &mut impl WorkspaceState,
    caller_id: &DeviceId,
    workspace_id: WorkspaceId,
    name: &str,
) -> Result<Change<Workspace>, ServerError> {
    validate_name(name)?;
    let workspace = find_member_workspace_mut(state, caller_id, workspace_id)?;
    let earlier_name = mem::replace(&mut workspace.name, name.to_owned());

    Ok(Change::recorded(
        workspace.clone(),
        ChangeTopic::Workspaces,
        format!("Renamed workspace {earlier_name} to {name}"),
    ))
}
