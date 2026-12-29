use std::collections::BTreeSet;
use std::sync::Arc;

use agon_shared::answering::{
    Change, PathValue, ServerDesk, ServerError, SignedRequest,
    parse_json_body,
};
use agon_shared::ids::{DeviceId, WorkspaceId};
use agon_shared::wire::{ChangeTopic, DEVICE_HEADER};
use axum::extract::{Request, State};
use axum::http::StatusCode;
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};

use crate::features::choose_devices::ChangeWorkspaceKeyRequest;
use crate::shared::{
    SealedWorkspaceKey, WorkspaceServer, WorkspaceState, name_workspace,
    require_workspace_member,
};

const FIRST_GENERATION: u64 = 0;
const FOREIGN_KEY: &str =
    "a new key belongs to another workspace or change of its key";
const OTHER_GENERATION: &str = "the workspace key was changed meanwhile";
const OTHER_MEMBERS: &str = "the devices of the workspace changed meanwhile";

pub async fn change_workspace_key<Server: WorkspaceServer>(
    State(server): State<Arc<Server>>,
    PathValue(workspace_id): PathValue<WorkspaceId>,
    request: SignedRequest,
) -> Result<StatusCode, ServerError> {
    request.caller.require_client()?;
    let change: ChangeWorkspaceKeyRequest = parse_json_body(&request.body)?;
    let caller_id = &request.caller.device_id;
    server.apply(caller_id, |state, _now| {
        replace_workspace_key(state, caller_id, workspace_id, &change)
    })?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn refuse_unread_keys<Server>(
    State(server): State<Arc<Server>>,
    request: Request,
    next: Next,
) -> Response
where
    Server: ServerDesk<State: WorkspaceState>,
{
    let header = request.headers().get(DEVICE_HEADER);
    let caller = header.and_then(|header| header.to_str().ok());
    let has_unread_key = caller.map_or(Ok(false), |device_text| {
        let device_id = DeviceId(device_text.to_owned());
        server.read(|state| {
            Ok(state.workspace_book().has_unread_key(&device_id))
        })
    });
    match has_unread_key {
        Ok(false) => next.run(request).await,
        Ok(true) => ServerError::UnreadWorkspaceKey.into_response(),
        Err(problem) => problem.into_response(),
    }
}

pub fn ask_for_new_keys(
    state: &mut impl WorkspaceState,
    workspace_ids: &[WorkspaceId],
) {
    for workspace_id in workspace_ids {
        state.workspace_book_mut().ask_for_new_key(*workspace_id);
    }
}

pub fn grant_workspace(
    state: &mut impl WorkspaceState,
    device_id: &DeviceId,
    sealed_key: &SealedWorkspaceKey,
) -> Result<(), ServerError> {
    let workspace_id = sealed_key.workspace_id;
    if state.workspace_book().find(workspace_id).is_none() {
        return Err(ServerError::NotFound("the workspace"));
    }
    state.let_in(device_id, workspace_id, &sealed_key.membership_proof)?;
    state.workspace_book_mut().store_key(device_id, sealed_key);
    Ok(())
}

pub fn current_key_generation(
    state: &impl WorkspaceState,
    workspace_id: WorkspaceId,
) -> u64 {
    let members = state.list_members();
    members
        .iter()
        .filter(|member| member.opens(workspace_id))
        .filter_map(|client| {
            state.workspace_book().find_key(client.id, workspace_id)
        })
        .map(|stored_key| stored_key.generation)
        .max()
        .unwrap_or(FIRST_GENERATION)
}

pub fn holds_generation(
    state: &impl WorkspaceState,
    device_id: &DeviceId,
    offered: &SealedWorkspaceKey,
) -> bool {
    let book = state.workspace_book();
    book.find_key(device_id, offered.workspace_id)
        .is_some_and(|stored| stored.generation >= offered.generation)
}

pub fn require_current_key(
    state: &impl WorkspaceState,
    offered: &SealedWorkspaceKey,
) -> Result<(), ServerError> {
    let current = current_key_generation(state, offered.workspace_id);
    if offered.generation == current {
        return Ok(());
    }
    Err(ServerError::UnreadWorkspaceKey)
}

pub fn refuse_older_key(
    state: &impl WorkspaceState,
    device_id: &DeviceId,
    offered: &SealedWorkspaceKey,
) -> Result<(), ServerError> {
    let book = state.workspace_book();
    let stored = book.find_key(device_id, offered.workspace_id);
    if stored.is_none_or(|stored| stored.generation <= offered.generation) {
        return Ok(());
    }
    Err(ServerError::UnreadWorkspaceKey)
}

fn replace_workspace_key(
    state: &mut impl WorkspaceState,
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
        state.workspace_book_mut().mark_key_unread(device_id);
    }
    state.workspace_book_mut().stop_asking_for_key(workspace_id);
    let event_text = format!(
        "Changed the key of workspace {}",
        name_workspace(state, workspace_id)
    );
    Ok(Change::recorded((), ChangeTopic::Devices, event_text))
}

fn require_every_member(
    state: &impl WorkspaceState,
    caller_id: &DeviceId,
    workspace_id: WorkspaceId,
    change: &ChangeWorkspaceKeyRequest,
) -> Result<(), ServerError> {
    let recipients = change.new_keys.iter().map(|key| &key.device_id);
    let named: Vec<&DeviceId> =
        recipients.clone().chain(&change.left_out).collect();
    let named_once: BTreeSet<&DeviceId> = named.iter().copied().collect();
    let members: BTreeSet<&DeviceId> = state
        .list_members()
        .into_iter()
        .filter(|member| !member.is_revoked && member.is_in(workspace_id))
        .map(|member| member.id)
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
