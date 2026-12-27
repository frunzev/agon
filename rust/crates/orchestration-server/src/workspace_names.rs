use std::mem;

use axum::Json;
use axum::extract::State;
use orchestration_api::catalog::RenameWorkspaceRequest;
use orchestration_api::updates::ChangeTopic;
use orchestration_core::identifiers::{DeviceId, WorkspaceId};
use orchestration_core::naming::validate_name;
use orchestration_core::workspace::Workspace;
use uuid::Uuid;

use crate::authentication::SignedRequest;
use crate::change::Change;
use crate::error::ServerError;
use crate::extractors::{PathValue, parse_json_body};
use crate::member_workspaces::find_member_workspace_mut;
use crate::server::SharedServer;
use crate::stored_state::StoredState;

pub async fn rename_workspace(
    State(server): State<SharedServer>,
    PathValue(workspace_uuid): PathValue<Uuid>,
    request: SignedRequest,
) -> Result<Json<Workspace>, ServerError> {
    request.caller.require_client()?;
    let rename_request: RenameWorkspaceRequest =
        parse_json_body(&request.body)?;
    let workspace_id = WorkspaceId(workspace_uuid);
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
    state: &mut StoredState,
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
