use std::collections::BTreeSet;

use axum::extract::{Request, State};
use axum::http::StatusCode;
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use orchestration_api::accounts::SealedWorkspaceKey;
use orchestration_api::catalog::ChangeWorkspaceKeyRequest;
use orchestration_api::routes::DEVICE_HEADER;
use orchestration_api::updates::ChangeTopic;
use orchestration_core::device::{Device, DeviceRole};
use orchestration_core::identifiers::{DeviceId, WorkspaceId};
use uuid::Uuid;

use crate::authentication::SignedRequest;
use crate::change::Change;
use crate::error::ServerError;
use crate::extractors::{PathValue, parse_json_body};
use crate::memberships::{grant_workspace, require_workspace_member};
use crate::server::SharedServer;
use crate::stored_state::StoredState;
use crate::workspaces::name_workspace;

const FIRST_GENERATION: u64 = 0;
const FOREIGN_KEY: &str =
    "a new key belongs to another workspace or change of its key";
const OTHER_GENERATION: &str = "the workspace key was changed meanwhile";
const OTHER_MEMBERS: &str = "the devices of the workspace changed meanwhile";

pub async fn change_workspace_key(
    State(server): State<SharedServer>,
    PathValue(workspace_uuid): PathValue<Uuid>,
    request: SignedRequest,
) -> Result<StatusCode, ServerError> {
    request.caller.require_client()?;
    let change: ChangeWorkspaceKeyRequest = parse_json_body(&request.body)?;
    let workspace_id = WorkspaceId(workspace_uuid);
    let caller_id = &request.caller.device_id;
    server.apply(caller_id, |state, _now| {
        replace_workspace_key(state, caller_id, workspace_id, &change)
    })?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn refuse_unread_keys(
    State(server): State<SharedServer>,
    request: Request,
    next: Next,
) -> Response {
    let header = request.headers().get(DEVICE_HEADER);
    let caller = header.and_then(|header| header.to_str().ok());
    let has_unread_key = caller.map_or(Ok(false), |device_text| {
        let device_id = DeviceId(device_text.to_owned());
        server.read(|state| Ok(state.unread_new_keys.contains(&device_id)))
    });
    match has_unread_key {
        Ok(false) => next.run(request).await,
        Ok(true) => ServerError::UnreadWorkspaceKey.into_response(),
        Err(problem) => problem.into_response(),
    }
}

pub fn ask_for_new_keys(
    state: &mut StoredState,
    workspace_ids: &[WorkspaceId],
) {
    for workspace_id in workspace_ids {
        if state.workspaces.contains_key(workspace_id) {
            state.workspaces_needing_new_key.insert(*workspace_id);
        }
    }
}

pub fn current_key_generation(
    state: &StoredState,
    workspace_id: WorkspaceId,
) -> u64 {
    let clients = state.devices.values().filter(|device| {
        is_present_member(device, workspace_id)
            && device.role != DeviceRole::Runner
    });
    clients
        .filter_map(|client| find_stored_key(state, &client.id, workspace_id))
        .map(|stored_key| stored_key.generation)
        .max()
        .unwrap_or(FIRST_GENERATION)
}

pub fn holds_generation(
    state: &StoredState,
    device_id: &DeviceId,
    offered: &SealedWorkspaceKey,
) -> bool {
    find_stored_key(state, device_id, offered.workspace_id)
        .is_some_and(|stored| stored.generation >= offered.generation)
}

pub fn require_current_key(
    state: &StoredState,
    offered: &SealedWorkspaceKey,
) -> Result<(), ServerError> {
    let current = current_key_generation(state, offered.workspace_id);
    if offered.generation == current {
        return Ok(());
    }
    Err(ServerError::UnreadWorkspaceKey)
}

pub fn refuse_older_key(
    state: &StoredState,
    device_id: &DeviceId,
    offered: &SealedWorkspaceKey,
) -> Result<(), ServerError> {
    let stored = find_stored_key(state, device_id, offered.workspace_id);
    if stored.is_none_or(|stored| stored.generation <= offered.generation) {
        return Ok(());
    }
    Err(ServerError::UnreadWorkspaceKey)
}

fn find_stored_key<'state>(
    state: &'state StoredState,
    device_id: &DeviceId,
    workspace_id: WorkspaceId,
) -> Option<&'state SealedWorkspaceKey> {
    let stored_keys = state.workspace_keys.get(device_id)?;
    stored_keys
        .iter()
        .find(|stored| stored.workspace_id == workspace_id)
}

fn is_present_member(device: &Device, workspace_id: WorkspaceId) -> bool {
    !device.revoked && device.workspaces.contains(&workspace_id)
}

fn replace_workspace_key(
    state: &mut StoredState,
    caller_id: &DeviceId,
    workspace_id: WorkspaceId,
    change: &ChangeWorkspaceKeyRequest,
) -> Result<Change<()>, ServerError> {
    require_workspace_member(state, caller_id, workspace_id)?;
    if change.expected_generation
        != current_key_generation(state, workspace_id)
    {
        return Err(ServerError::Conflict(OTHER_GENERATION.to_owned()));
    }
    let next_generation = change.expected_generation.checked_add(1);
    let has_foreign_key = change.new_keys.iter().any(|new_key| {
        let sealed_key = &new_key.sealed_workspace_key;
        sealed_key.workspace_id != workspace_id
            || Some(sealed_key.generation) != next_generation
    });
    if has_foreign_key {
        return Err(ServerError::Invalid(FOREIGN_KEY.to_owned()));
    }
    require_every_member(state, caller_id, workspace_id, change)?;

    for new_key in &change.new_keys {
        let device_id = &new_key.device_id;
        grant_workspace(state, device_id, &new_key.sealed_workspace_key)?;
        state.unread_new_keys.insert(device_id.clone());
    }
    state.workspaces_needing_new_key.remove(&workspace_id);
    let event_text = format!(
        "Changed the key of workspace {}",
        name_workspace(state, workspace_id)
    );
    Ok(Change::recorded((), ChangeTopic::Devices, event_text))
}

fn require_every_member(
    state: &StoredState,
    caller_id: &DeviceId,
    workspace_id: WorkspaceId,
    change: &ChangeWorkspaceKeyRequest,
) -> Result<(), ServerError> {
    let recipients = change.new_keys.iter().map(|key| &key.device_id);
    let named: Vec<&DeviceId> =
        recipients.clone().chain(&change.left_out).collect();
    let named_once: BTreeSet<&DeviceId> = named.iter().copied().collect();
    let members: BTreeSet<&DeviceId> = state
        .devices
        .values()
        .filter(|device| is_present_member(device, workspace_id))
        .map(|device| &device.id)
        .collect();
    let covers_every_member = named.len() == named_once.len()
        && named_once == members
        && recipients
            .into_iter()
            .any(|recipient| recipient == caller_id);
    if covers_every_member {
        return Ok(());
    }
    Err(ServerError::Conflict(OTHER_MEMBERS.to_owned()))
}
