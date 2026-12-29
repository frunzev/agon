use std::time::SystemTime;

use axum::extract::State;
use axum::http::StatusCode;
use orchestration_core::identifiers::{AttachedFileId, WorkspaceId};
use orchestration_security::attached_file_ids::check_attached_file;
use tokio::task::spawn_blocking;
use uuid::Uuid;

use crate::attached_file_storage::{
    ATTACHED_FILE_LIFETIME, AttachedFileStorage,
};
use crate::authentication::{AuthenticatedDevice, SignedRequest};
use crate::error::ServerError;
use crate::extractors::PathValue;
use crate::memberships::require_workspace_member;
use crate::persistence::storage_error;
use crate::run_workspaces::find_run_workspace;
use crate::runs::holds_step;
use crate::server::{Server, SharedServer};
use crate::stored_state::StoredState;

const NO_WORK_THERE: &str = "the runner works on nothing in that workspace";

pub async fn save_attached_file(
    State(server): State<SharedServer>,
    PathValue((workspace_uuid, file_uuid)): PathValue<(Uuid, Uuid)>,
    request: SignedRequest,
) -> Result<StatusCode, ServerError> {
    let workspace_id = WorkspaceId(workspace_uuid);
    let file_id = AttachedFileId(file_uuid);
    server.read(|state| {
        require_file_sender(state, &request.caller, workspace_id)
    })?;
    check_attached_file(file_id, &request.body)
        .map_err(|problem| ServerError::Invalid(problem.to_string()))?;
    use_storage(&server, move |storage| {
        storage.save_new(workspace_id, file_id, &request.body)
    })
    .await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn show_attached_file(
    State(server): State<SharedServer>,
    PathValue((workspace_uuid, file_uuid)): PathValue<(Uuid, Uuid)>,
    request: SignedRequest,
) -> Result<Vec<u8>, ServerError> {
    let workspace_id = WorkspaceId(workspace_uuid);
    require_member(&server, &request, workspace_id)?;
    use_storage(&server, move |storage| {
        storage.read(workspace_id, AttachedFileId(file_uuid))
    })
    .await
}

pub async fn use_storage<Outcome: Send + 'static>(
    server: &Server,
    work: impl FnOnce(&AttachedFileStorage) -> Result<Outcome, ServerError>
    + Send
    + 'static,
) -> Result<Outcome, ServerError> {
    let storage = open_storage(server);
    spawn_blocking(move || work(&storage))
        .await
        .map_err(storage_error)?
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

fn require_file_sender(
    state: &StoredState,
    caller: &AuthenticatedDevice,
    workspace_id: WorkspaceId,
) -> Result<(), ServerError> {
    let caller_id = &caller.device_id;
    require_workspace_member(state, caller_id, workspace_id)?;
    let works_there = state.runs.values().any(|record| {
        holds_step(&record.run, caller_id)
            && find_run_workspace(state, record) == Some(workspace_id)
    });
    if caller.is_client() || works_there {
        return Ok(());
    }
    Err(ServerError::Forbidden(NO_WORK_THERE))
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
