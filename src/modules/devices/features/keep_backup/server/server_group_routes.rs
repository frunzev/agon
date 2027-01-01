use std::collections::BTreeSet;
use std::time::Duration;

use agon_shared::answering::{
    PathValue, QueryValue, ServerError, SignedRequest, parse_json_body,
};
use agon_shared::changes::Change;
use agon_shared::files::storage_error;
use agon_shared::ids::{AttachedFileId, DeviceId, WorkspaceId};
use axum::Json;
use axum::extract::State;
use axum::http::{StatusCode, header};
use axum::response::{IntoResponse, Response};
use tokio::time::timeout;
use uuid::Uuid;

use super::returned_work::{
    ReturnWorkAnswer, ReturnWorkRequest, accept_returned_work,
};
use crate::devices::shared::{
    JoinServerGroupRequest, ReplicaQuery, ServerGroup, ServerGroupView,
    SharedServer, StoredFile, StoredState, remove_member, request_backup,
    withdraw_backup,
};
use crate::tasks::{AttachedFileStorage, use_storage};

pub const REPLICA_WAIT: Duration = Duration::from_secs(5);
const JSON_CONTENT_TYPE: &str = "application/json";

type BackupChange = fn(
    &mut StoredState,
    &DeviceId,
    &DeviceId,
) -> Result<Change<ServerGroup>, ServerError>;

pub async fn show_server_group(
    State(server): State<SharedServer>,
    _request: SignedRequest,
) -> Result<Json<ServerGroupView>, ServerError> {
    Ok(Json(server.describe_group()?))
}

pub async fn register_server_member(
    State(server): State<SharedServer>,
    request: SignedRequest,
) -> Result<Json<ServerGroupView>, ServerError> {
    request.caller.require_client()?;
    let join_request: JoinServerGroupRequest = parse_json_body(&request.body)?;
    server.register_member(&request.caller.device_id, &join_request.member)?;
    Ok(Json(server.describe_group()?))
}

pub async fn remove_server_member(
    State(server): State<SharedServer>,
    PathValue(device_text): PathValue<String>,
    request: SignedRequest,
) -> Result<Json<ServerGroupView>, ServerError> {
    let caller = &request.caller.device_id;
    let device_id = DeviceId(device_text);
    server.apply(caller, |state, _now| {
        remove_member(state, caller, &device_id)
    })?;
    Ok(Json(server.describe_group()?))
}

fn change_backup(
    server: &SharedServer,
    request: &SignedRequest,
    device_text: String,
    change: BackupChange,
) -> Result<Json<ServerGroupView>, ServerError> {
    request.caller.require_client()?;
    let device_id = DeviceId(device_text);
    let caller_id = &request.caller.device_id;
    server.apply(caller_id, |state, _now| {
        change(state, caller_id, &device_id)
    })?;
    Ok(Json(server.describe_group()?))
}

pub async fn request_server_backup(
    State(server): State<SharedServer>,
    PathValue(device_text): PathValue<String>,
    request: SignedRequest,
) -> Result<Json<ServerGroupView>, ServerError> {
    change_backup(&server, &request, device_text, request_backup)
}

pub async fn withdraw_server_backup(
    State(server): State<SharedServer>,
    PathValue(device_text): PathValue<String>,
    request: SignedRequest,
) -> Result<Json<ServerGroupView>, ServerError> {
    change_backup(&server, &request, device_text, withdraw_backup)
}

pub async fn fetch_replica(
    State(server): State<SharedServer>,
    QueryValue(query): QueryValue<ReplicaQuery>,
    request: SignedRequest,
) -> Result<Response, ServerError> {
    require_server_member(&server, &request)?;
    server.record_copy_request(&request.caller.device_id, query.after)?;

    let mut revisions = server.subscribe_to_revisions();
    let newer_revision = revisions.wait_for(|latest| *latest > query.after);
    let replica_wait = server.settings().long_poll_timeout.min(REPLICA_WAIT);
    let changed_in_time = timeout(replica_wait, newer_revision)
        .await
        .is_ok_and(|waited| waited.is_ok());
    if !changed_in_time {
        return Ok(StatusCode::NO_CONTENT.into_response());
    }
    let caller_id = &request.caller.device_id;
    let replica_bytes = server.read(|state| {
        require_group_member(state, caller_id)?;
        serde_json::to_vec(state).map_err(storage_error)
    })?;
    let content_type = [(header::CONTENT_TYPE, JSON_CONTENT_TYPE)];
    Ok((content_type, replica_bytes).into_response())
}

pub async fn return_work(
    State(server): State<SharedServer>,
    request: SignedRequest,
) -> Result<Json<ReturnWorkAnswer>, ServerError> {
    request.caller.require_client()?;
    require_server_member(&server, &request)?;
    let returned: ReturnWorkRequest = parse_json_body(&request.body)?;
    let caller_id = &request.caller.device_id;
    let answer = server.apply(caller_id, |state, _now| {
        accept_returned_work(state, caller_id, returned)
    })?;
    Ok(Json(answer))
}

pub async fn list_stored_files(
    State(server): State<SharedServer>,
    request: SignedRequest,
) -> Result<Json<BTreeSet<StoredFile>>, ServerError> {
    require_server_member(&server, &request)?;
    use_storage(&server, AttachedFileStorage::list)
        .await
        .map(Json)
}

pub async fn show_stored_file(
    State(server): State<SharedServer>,
    PathValue((workspace_uuid, file_uuid)): PathValue<(Uuid, Uuid)>,
    request: SignedRequest,
) -> Result<Vec<u8>, ServerError> {
    require_server_member(&server, &request)?;
    use_storage(&server, move |storage| {
        storage.read(WorkspaceId(workspace_uuid), AttachedFileId(file_uuid))
    })
    .await
}

fn require_server_member(
    server: &SharedServer,
    request: &SignedRequest,
) -> Result<(), ServerError> {
    let caller_id = &request.caller.device_id;
    server.read(|state| require_group_member(state, caller_id))
}

fn require_group_member(
    state: &StoredState,
    device_id: &DeviceId,
) -> Result<(), ServerError> {
    let member = state.server_group.find_member_of_device(device_id);
    if member.is_none() {
        return Err(ServerError::Forbidden(
            "only a device keeping the app server can copy it",
        ));
    }
    Ok(())
}
