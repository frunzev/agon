use std::sync::Arc;

use agon_shared::answering::{
    Change, PathValue, ServerError, SignedRequest,
};
use agon_shared::ids::{DeviceId, WorkspaceId};
use agon_shared::wire::ChangeTopic;
use axum::extract::State;
use axum::http::StatusCode;

use crate::shared::{
    WorkspaceNeighbours, WorkspaceServer, require_workspace_member,
};

const LAST_WORKSPACE_COUNT: usize = 1;

pub async fn delete_workspace<Server: WorkspaceServer>(
    State(server): State<Arc<Server>>,
    PathValue(workspace_id): PathValue<WorkspaceId>,
    request: SignedRequest,
) -> Result<StatusCode, ServerError> {
    request.caller.require_client()?;
    let caller_id = &request.caller.device_id;
    server.apply(caller_id, |state, _now| {
        drop_workspace(state, caller_id, workspace_id)
    })?;
    Ok(StatusCode::NO_CONTENT)
}

fn drop_workspace(
    state: &mut impl WorkspaceNeighbours,
    caller_id: &DeviceId,
    workspace_id: WorkspaceId,
) -> Result<Change<()>, ServerError> {
    let workspace = state
        .workspace_book()
        .find(workspace_id)
        .ok_or(ServerError::NotFound("the workspace"))?
        .clone();
    require_workspace_member(state, caller_id, workspace_id)?;
    if state.workspace_book().list().count() <= LAST_WORKSPACE_COUNT {
        return Err(ServerError::Conflict(
            "the last workspace cannot be deleted".to_owned(),
        ));
    }

    state.remove_work_in(&workspace)?;
    for device_id in list_device_ids(state) {
        state.let_out(&device_id, workspace_id);
    }
    state.workspace_book_mut().remove(workspace_id);
    state.remove_what_no_workspace_sees();
    let event_text = format!("Deleted workspace {}", workspace.name);
    Ok(Change::recorded((), ChangeTopic::Workspaces, event_text))
}

fn list_device_ids(state: &impl WorkspaceNeighbours) -> Vec<DeviceId> {
    let members = state.list_members();
    members.iter().map(|member| member.id.clone()).collect()
}
