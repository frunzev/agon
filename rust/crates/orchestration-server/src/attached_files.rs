use std::time::SystemTime;

use axum::extract::State;
use axum::http::StatusCode;
use orchestration_core::identifiers::{AttachedFileId, WorkspaceId};
use uuid::Uuid;

use crate::attached_file_storage::{
    ATTACHED_FILE_LIFETIME, AttachedFileStorage,
};
use crate::authentication::SignedRequest;
use crate::error::ServerError;
use crate::extractors::PathValue;
use crate::memberships::require_workspace_member;
use crate::server::{Server, SharedServer};

pub async fn save_attached_file(
    State(server): State<SharedServer>,
    PathValue((workspace_uuid, file_uuid)): PathValue<(Uuid, Uuid)>,
    request: SignedRequest,
) -> Result<StatusCode, ServerError> {
    request.caller.require_client()?;
    let workspace_id = WorkspaceId(workspace_uuid);
    require_member(&server, &request, workspace_id)?;
    open_storage(&server).save(
        workspace_id,
        AttachedFileId(file_uuid),
        &request.body,
    )?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn show_attached_file(
    State(server): State<SharedServer>,
    PathValue((workspace_uuid, file_uuid)): PathValue<(Uuid, Uuid)>,
    request: SignedRequest,
) -> Result<Vec<u8>, ServerError> {
    let workspace_id = WorkspaceId(workspace_uuid);
    require_member(&server, &request, workspace_id)?;
    open_storage(&server).read(workspace_id, AttachedFileId(file_uuid))
}

pub fn remove_old_attached_files(server: &Server) -> Result<(), ServerError> {
    let now = SystemTime::from(server.now());
    let oldest_kept = now
        .checked_sub(ATTACHED_FILE_LIFETIME)
        .unwrap_or(SystemTime::UNIX_EPOCH);
    open_storage(server).remove_files_saved_before(oldest_kept)
}

fn open_storage(server: &Server) -> AttachedFileStorage {
    AttachedFileStorage::new(&server.settings().data_directory)
}

fn require_member(
    server: &Server,
    request: &SignedRequest,
    workspace_id: WorkspaceId,
) -> Result<(), ServerError> {
    let caller_id = &request.caller.device_id;
    server
        .read(|state| require_workspace_member(state, caller_id, workspace_id))
}
