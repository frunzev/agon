use std::sync::Arc;

use agon_shared::answering::{
    PathValue, ServerError, SignedRequest, parse_json_body,
};
use agon_shared::ids::WorkspaceId;
use axum::extract::State;
use axum::http::StatusCode;
use axum::routing::{get, put};
use axum::{Json, Router};

use super::{
    CreateWorkspaceRequest, RenameWorkspaceRequest, WORKSPACE, WORKSPACE_NAME,
    WORKSPACES, rules,
};
use crate::workspaces::shared::{
    Workspace, WorkspaceAnswers, WorkspaceServer,
};

pub fn answer_requests<Server: WorkspaceServer>() -> Router<Arc<Server>> {
    Router::new()
        .route(
            WORKSPACES,
            get(list_workspaces::<Server>).post(create_workspace::<Server>),
        )
        .route(WORKSPACE, axum::routing::delete(delete_workspace::<Server>))
        .route(WORKSPACE_NAME, put(rename_workspace::<Server>))
}

async fn list_workspaces<Server: WorkspaceServer>(
    State(server): State<Arc<Server>>,
    request: SignedRequest,
) -> Result<Json<Vec<Workspace>>, ServerError> {
    let caller_id = &request.caller.device_id;
    let workspaces =
        server.read(|state| Ok(rules::list_own_workspaces(state, caller_id)));
    Ok(Json(workspaces?))
}

async fn create_workspace<Server: WorkspaceServer>(
    State(server): State<Arc<Server>>,
    request: SignedRequest,
) -> Result<(StatusCode, Json<Workspace>), ServerError> {
    request.caller.require_client()?;
    let wanted: CreateWorkspaceRequest<
        <Server::State as WorkspaceAnswers>::SharedSkills,
    > = parse_json_body(&request.body)?;
    let caller_id = &request.caller.device_id;
    let sealed_key = &wanted.sealed_workspace_key;
    let workspace = server.apply(caller_id, |state, _now| {
        rules::require_new_workspace(
            state,
            &wanted.name,
            sealed_key.workspace_id,
        )?;
        state.share_skills(caller_id, &wanted.shared_skills)?;
        Ok(rules::open_workspace(
            state,
            caller_id,
            &wanted.name,
            sealed_key,
            &wanted.proofs,
            server.public_address(),
        )?)
    })?;
    Ok((StatusCode::CREATED, Json(workspace)))
}

async fn rename_workspace<Server: WorkspaceServer>(
    State(server): State<Arc<Server>>,
    PathValue(workspace_id): PathValue<WorkspaceId>,
    request: SignedRequest,
) -> Result<Json<Workspace>, ServerError> {
    request.caller.require_client()?;
    let wanted: RenameWorkspaceRequest = parse_json_body(&request.body)?;
    let caller_id = &request.caller.device_id;
    let workspace = server.apply(caller_id, |state, _now| {
        let name = &wanted.name;
        Ok(rules::rename_workspace(
            state,
            caller_id,
            workspace_id,
            name,
        )?)
    })?;
    Ok(Json(workspace))
}

async fn delete_workspace<Server: WorkspaceServer>(
    State(server): State<Arc<Server>>,
    PathValue(workspace_id): PathValue<WorkspaceId>,
    request: SignedRequest,
) -> Result<StatusCode, ServerError> {
    request.caller.require_client()?;
    let caller_id = &request.caller.device_id;
    server.apply(caller_id, |state, _now| {
        Ok(rules::delete_workspace(state, caller_id, workspace_id)?)
    })?;
    Ok(StatusCode::NO_CONTENT)
}
