use std::sync::Arc;

use agon_shared::answering::{
    PathValue, ServerDesk, ServerError, SignedRequest, parse_json_body,
};
use agon_shared::changes::Change;
use agon_shared::ids::{DeviceId, WorkspaceId};
use agon_shared::wire::{DEVICE_HEADER, KEY_REVISION_HEADER};
use axum::extract::{Request, State};
use axum::http::{HeaderMap, StatusCode};
use axum::middleware::{Next, from_fn_with_state};
use axum::response::{IntoResponse, Response};
use axum::routing::{delete, post, put};
use axum::{Json, Router};

use super::{
    AddWorkspaceDeviceRequest, ChangeWorkspaceKeyRequest, WORKSPACE_DEVICE,
    WORKSPACE_DEVICES, WORKSPACE_KEY, rules,
};
use crate::workspaces::shared::{
    WorkspaceAnswers, WorkspaceServer, WorkspaceState,
};

pub fn answer_requests<Server: WorkspaceServer>() -> Router<Arc<Server>> {
    Router::new()
        .route(WORKSPACE_DEVICES, post(add_device::<Server>))
        .route(WORKSPACE_DEVICE, delete(remove_device::<Server>))
        .route(WORKSPACE_KEY, put(change_key::<Server>))
}

pub fn require_read_keys<Server: WorkspaceServer>(
    server: &Arc<Server>,
    requests: Router<Arc<Server>>,
) -> Router<Arc<Server>> {
    let refuse =
        from_fn_with_state(Arc::clone(server), refuse_unread_keys::<Server>);
    requests.layer(refuse)
}

pub async fn refuse_unread_keys<Server>(
    State(server): State<Arc<Server>>,
    request: Request,
    next: Next,
) -> Response
where
    Server: ServerDesk<State: WorkspaceState>,
{
    let caller = read_header(request.headers(), DEVICE_HEADER);
    let revision_text = read_header(request.headers(), KEY_REVISION_HEADER);
    let has_unread_key = caller.map_or(Ok(false), |device_text| {
        let device_id = DeviceId(device_text.to_owned());
        server.read(|state| {
            let book = state.workspace_book();
            let is_outdated = revision_text.is_some_and(|text| {
                text.parse() != Ok(book.key_revision(&device_id))
            });
            Ok(is_outdated || book.has_unread_key(&device_id))
        })
    });
    match has_unread_key {
        Ok(false) => next.run(request).await,
        Ok(true) => ServerError::UnreadWorkspaceKey.into_response(),
        Err(problem) => problem.into_response(),
    }
}

fn read_header<'headers>(
    headers: &'headers HeaderMap,
    name: &str,
) -> Option<&'headers str> {
    headers.get(name)?.to_str().ok()
}

async fn add_device<Server: WorkspaceServer>(
    State(server): State<Arc<Server>>,
    PathValue(workspace_id): PathValue<WorkspaceId>,
    request: SignedRequest,
) -> Result<Json<<Server::State as WorkspaceAnswers>::DeviceView>, ServerError>
{
    let wanted: AddWorkspaceDeviceRequest = parse_json_body(&request.body)?;
    let caller_id = &request.caller.device_id;
    if &wanted.device_id != caller_id {
        request.caller.require_client()?;
    }
    let device = server.apply(caller_id, |state, now| {
        let added =
            rules::add_device(state, caller_id, workspace_id, &wanted, now)?;
        Ok(Change {
            outcome: state.show_device(&wanted.device_id)?,
            effect: added.effect,
        })
    })?;
    Ok(Json(device))
}

async fn remove_device<Server: WorkspaceServer>(
    State(server): State<Arc<Server>>,
    PathValue((workspace_id, member_id)): PathValue<(WorkspaceId, DeviceId)>,
    request: SignedRequest,
) -> Result<StatusCode, ServerError> {
    request.caller.require_client()?;
    let caller_id = &request.caller.device_id;
    server.apply(caller_id, |state, _now| {
        Ok(rules::remove_device(
            state,
            caller_id,
            workspace_id,
            &member_id,
        )?)
    })?;
    Ok(StatusCode::NO_CONTENT)
}

async fn change_key<Server: WorkspaceServer>(
    State(server): State<Arc<Server>>,
    PathValue(workspace_id): PathValue<WorkspaceId>,
    request: SignedRequest,
) -> Result<StatusCode, ServerError> {
    request.caller.require_client()?;
    let wanted: ChangeWorkspaceKeyRequest = parse_json_body(&request.body)?;
    let caller_id = &request.caller.device_id;
    server.apply(caller_id, |state, now| {
        Ok(rules::change_key(
            state,
            caller_id,
            workspace_id,
            &wanted,
            now,
        )?)
    })?;
    Ok(StatusCode::NO_CONTENT)
}
