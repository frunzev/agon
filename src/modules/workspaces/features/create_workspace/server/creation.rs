use std::sync::Arc;

use agon_shared::answering::{
    Change, ServerError, SignedRequest, parse_json_body,
};
use agon_shared::ids::DeviceId;
use agon_shared::names::validate_name;
use agon_shared::policies::{ApprovalPolicy, ProtectedFiles};
use agon_shared::wire::ChangeTopic;
use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;

use crate::features::create_workspace::CreateWorkspaceRequest;
use crate::shared::{
    Workspace, WorkspaceNeighbours, WorkspaceServer, is_workspace_member,
};

pub async fn list_workspaces<Server: WorkspaceServer>(
    State(server): State<Arc<Server>>,
    request: SignedRequest,
) -> Result<Json<Vec<Workspace>>, ServerError> {
    let caller_id = &request.caller.device_id;
    let workspaces = server.read(|state| {
        let own_workspaces =
            state.workspace_book().list().filter(|workspace| {
                is_workspace_member(state, caller_id, workspace.id)
            });
        Ok(own_workspaces.cloned().collect())
    });
    Ok(Json(workspaces?))
}

pub async fn create_workspace<Server: WorkspaceServer>(
    State(server): State<Arc<Server>>,
    request: SignedRequest,
) -> Result<(StatusCode, Json<Workspace>), ServerError> {
    request.caller.require_client()?;
    let create_request = parse_json_body(&request.body)?;
    let caller_id = &request.caller.device_id;
    let workspace = server.apply(caller_id, |state, _now| {
        open_workspace(
            state,
            caller_id,
            &create_request,
            server.public_address(),
        )
    })?;
    Ok((StatusCode::CREATED, Json(workspace)))
}

fn open_workspace<Neighbours: WorkspaceNeighbours>(
    state: &mut Neighbours,
    creator_id: &DeviceId,
    request: &CreateWorkspaceRequest<Neighbours::SharedSkills>,
    public_address: &str,
) -> Result<Change<Workspace>, ServerError> {
    validate_name(&request.name)?;
    let sealed_key = &request.sealed_workspace_key;
    let workspace_id = sealed_key.workspace_id;
    if state.workspace_book().find(workspace_id).is_some() {
        return Err(ServerError::Conflict(
            "the workspace already exists".to_owned(),
        ));
    }
    let workspace = Workspace {
        id: workspace_id,
        name: request.name.clone(),
        app_server_address: public_address.to_owned(),
        approval_policy: ApprovalPolicy::default(),
        protected_files: ProtectedFiles::default(),
    };
    state.share_skills(creator_id, &request.shared_skills)?;
    let proof = &sealed_key.membership_proof;
    state.let_in(creator_id, workspace_id, proof)?;
    let book = state.workspace_book_mut();
    book.add(workspace.clone());
    book.store_key(creator_id, sealed_key);
    let event_text = format!("Created workspace {}", workspace.name);
    Ok(Change::recorded(
        workspace,
        ChangeTopic::Workspaces,
        event_text,
    ))
}
