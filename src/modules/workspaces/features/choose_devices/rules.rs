use std::collections::BTreeSet;

use agon_shared::changes::{Change, ChangeTopic};
use agon_shared::ids::{DeviceId, WorkspaceId};
use agon_shared::refusals::Refusal;
use chrono::{DateTime, TimeDelta, Utc};

use super::{AddWorkspaceDeviceRequest, ChangeWorkspaceKeyRequest};
use crate::workspaces::shared::{
    SealedWorkspaceKey, WorkspaceState, is_workspace_member, name_member,
    name_workspace, require_device_access, require_workspace_member,
};

pub const MOST_KEY_CHANGES_A_DAY: usize = 32;
const ONE_DAY: TimeDelta = TimeDelta::days(1);
const FIRST_GENERATION: u64 = 0;
const TOO_MANY_CHANGES: &str =
    "this device changed the key of the workspace too often today";
const FOREIGN_KEY: &str =
    "a new key belongs to another workspace or change of its key";
const OTHER_GENERATION: &str = "the workspace key was changed meanwhile";
const OTHER_MEMBERS: &str = "the devices of the workspace changed meanwhile";

pub fn add_device(
    state: &mut impl WorkspaceState,
    caller_id: &DeviceId,
    workspace_id: WorkspaceId,
    wanted: &AddWorkspaceDeviceRequest,
) -> Result<Change<()>, Refusal> {
    require_workspace_member(state, caller_id, workspace_id)?;
    let sealed_key = &wanted.sealed_workspace_key;
    if sealed_key.workspace_id != workspace_id {
        return Err(Refusal::Invalid(
            "the sealed key belongs to another workspace".to_owned(),
        ));
    }
    let device_id = &wanted.device_id;
    let device = state
        .find_member(device_id)
        .ok_or(Refusal::NotFound("the device"))?;
    if device.is_revoked {
        return Err(Refusal::Conflict("the device is revoked".to_owned()));
    }
    let is_own_renewal = device_id == caller_id;
    if !is_own_renewal
        && device.is_in(workspace_id)
        && !is_newer_than_stored(state, device_id, sealed_key)
    {
        return Err(Refusal::Conflict(
            "the device is already in the workspace".to_owned(),
        ));
    }
    require_device_access(state, caller_id, device_id)?;

    if is_own_renewal {
        refuse_older_key(state, caller_id, sealed_key)?;
    } else {
        require_current_key(state, sealed_key)?;
    }
    grant_workspace(state, device_id, sealed_key)?;
    if !is_own_renewal {
        state.workspace_book_mut().mark_key_unread(device_id);
    }
    let event_text = format!(
        "Added {} to workspace {}",
        name_member(state, device_id),
        name_workspace(state, workspace_id)
    );
    Ok(Change::recorded((), ChangeTopic::Workspaces, event_text))
}

pub fn remove_device(
    state: &mut impl WorkspaceState,
    caller_id: &DeviceId,
    workspace_id: WorkspaceId,
    member_id: &DeviceId,
) -> Result<Change<()>, Refusal> {
    require_workspace_member(state, caller_id, workspace_id)?;
    state.require_no_kept_backup(member_id)?;
    refuse_last_client(state, member_id, workspace_id)?;
    if !is_workspace_member(state, member_id, workspace_id) {
        return Err(Refusal::NotFound("the workspace member"));
    }
    state.let_out(member_id, workspace_id);
    state
        .workspace_book_mut()
        .forget_key(member_id, workspace_id);
    ask_for_new_keys(state, &[workspace_id]);
    let event_text = format!(
        "Removed {} from workspace {}",
        name_member(state, member_id),
        name_workspace(state, workspace_id)
    );
    Ok(Change::recorded((), ChangeTopic::Workspaces, event_text))
}

pub fn change_key(
    state: &mut impl WorkspaceState,
    caller_id: &DeviceId,
    workspace_id: WorkspaceId,
    wanted: &ChangeWorkspaceKeyRequest,
    now: DateTime<Utc>,
) -> Result<Change<()>, Refusal> {
    require_workspace_member(state, caller_id, workspace_id)?;
    let a_day_ago = now - ONE_DAY;
    let todays_changes = state.workspace_book().count_key_changes(
        caller_id,
        workspace_id,
        a_day_ago,
    );
    if todays_changes >= MOST_KEY_CHANGES_A_DAY {
        return Err(Refusal::Conflict(TOO_MANY_CHANGES.to_owned()));
    }
    let current = find_current_generation(state, workspace_id);
    if wanted.expected_generation != current {
        return Err(Refusal::Conflict(OTHER_GENERATION.to_owned()));
    }
    let next_generation = current.checked_add(1);
    let has_foreign_key = wanted.new_keys.iter().any(|new_key| {
        let sealed_key = &new_key.sealed_workspace_key;
        sealed_key.workspace_id != workspace_id
            || Some(sealed_key.generation) != next_generation
    });
    if has_foreign_key {
        return Err(Refusal::Invalid(FOREIGN_KEY.to_owned()));
    }
    require_every_member(state, caller_id, workspace_id, wanted)?;

    for new_key in &wanted.new_keys {
        let device_id = &new_key.device_id;
        grant_workspace(state, device_id, &new_key.sealed_workspace_key)?;
        state.workspace_book_mut().mark_key_unread(device_id);
    }
    let book = state.workspace_book_mut();
    book.stop_asking_for_key(workspace_id);
    book.note_key_change(caller_id, workspace_id, now, a_day_ago);
    let event_text = format!(
        "Changed the key of workspace {}",
        name_workspace(state, workspace_id)
    );
    Ok(Change::recorded((), ChangeTopic::Devices, event_text))
}

pub fn refuse_last_client(
    state: &impl WorkspaceState,
    device_id: &DeviceId,
    workspace_id: WorkspaceId,
) -> Result<(), Refusal> {
    let stays_open = state
        .list_members()
        .iter()
        .any(|member| member.id != device_id && member.opens(workspace_id));
    if stays_open {
        return Ok(());
    }
    Err(Refusal::Conflict(format!(
        "{} is the only client in workspace {}; \
         add another client first, or delete the workspace",
        name_member(state, device_id),
        name_workspace(state, workspace_id)
    )))
}

pub fn ask_for_new_keys(
    state: &mut impl WorkspaceState,
    workspace_ids: &[WorkspaceId],
) {
    for workspace_id in workspace_ids {
        state.workspace_book_mut().ask_for_new_key(*workspace_id);
    }
}

pub fn grant_to_joined_device(
    state: &mut impl WorkspaceState,
    approver_id: &DeviceId,
    joined_id: &DeviceId,
    sealed_key: &SealedWorkspaceKey,
) -> Result<(), Refusal> {
    require_workspace_member(state, approver_id, sealed_key.workspace_id)?;
    require_current_key(state, sealed_key)?;
    let is_let_in_by_approver =
        state.find_member(joined_id).is_some_and(|joined| {
            !joined.is_revoked && joined.let_in_by == Some(approver_id)
        });
    if !is_let_in_by_approver {
        return Err(Refusal::Forbidden(
            "only the device that paired it lets it into a workspace",
        ));
    }
    grant_workspace(state, joined_id, sealed_key)
}

fn grant_workspace(
    state: &mut impl WorkspaceState,
    device_id: &DeviceId,
    sealed_key: &SealedWorkspaceKey,
) -> Result<(), Refusal> {
    let workspace_id = sealed_key.workspace_id;
    if !state.workspace_book().contains(workspace_id) {
        return Err(Refusal::NotFound("the workspace"));
    }
    state.let_in(device_id, workspace_id, &sealed_key.membership_proof)?;
    state.workspace_book_mut().store_key(device_id, sealed_key);
    Ok(())
}

fn require_current_key(
    state: &impl WorkspaceState,
    offered: &SealedWorkspaceKey,
) -> Result<(), Refusal> {
    let current = find_current_generation(state, offered.workspace_id);
    if offered.generation == current {
        return Ok(());
    }
    Err(Refusal::UnreadWorkspaceKey)
}

fn find_current_generation(
    state: &impl WorkspaceState,
    workspace_id: WorkspaceId,
) -> u64 {
    state
        .list_members()
        .into_iter()
        .filter(|member| member.opens(workspace_id))
        .filter_map(|client| {
            state.workspace_book().find_key(client.id, workspace_id)
        })
        .map(|stored_key| stored_key.generation)
        .max()
        .unwrap_or(FIRST_GENERATION)
}

fn is_newer_than_stored(
    state: &impl WorkspaceState,
    device_id: &DeviceId,
    offered: &SealedWorkspaceKey,
) -> bool {
    let book = state.workspace_book();
    book.find_key(device_id, offered.workspace_id)
        .is_none_or(|stored| stored.generation < offered.generation)
}

fn refuse_older_key(
    state: &impl WorkspaceState,
    device_id: &DeviceId,
    offered: &SealedWorkspaceKey,
) -> Result<(), Refusal> {
    let book = state.workspace_book();
    let stored = book.find_key(device_id, offered.workspace_id);
    if stored.is_none_or(|stored| stored.generation <= offered.generation) {
        return Ok(());
    }
    Err(Refusal::UnreadWorkspaceKey)
}

fn require_every_member(
    state: &impl WorkspaceState,
    caller_id: &DeviceId,
    workspace_id: WorkspaceId,
    wanted: &ChangeWorkspaceKeyRequest,
) -> Result<(), Refusal> {
    let recipients: BTreeSet<&DeviceId> =
        wanted.new_keys.iter().map(|key| &key.device_id).collect();
    let left_out: BTreeSet<&DeviceId> = wanted.left_out.iter().collect();
    let members: BTreeSet<&DeviceId> = state
        .list_members()
        .into_iter()
        .filter(|member| !member.is_revoked && member.is_in(workspace_id))
        .map(|member| member.id)
        .collect();
    let named_count = wanted.new_keys.len() + wanted.left_out.len();
    let named: BTreeSet<&DeviceId> =
        recipients.union(&left_out).copied().collect();
    let names_each_once = named_count == named.len();
    if names_each_once && named == members && recipients.contains(caller_id) {
        return Ok(());
    }
    Err(Refusal::Conflict(OTHER_MEMBERS.to_owned()))
}
