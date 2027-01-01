mod key_numbers;
mod returned_access;

use std::collections::BTreeSet;

use agon_shared::changes::{Change, ChangeTopic};
use agon_shared::ids::{DeviceId, WorkspaceId};
use agon_shared::refusals::Refusal;
use chrono::{DateTime, Utc};

use self::key_numbers::{
    confirms_handed_key, count_key_changes, find_agreed_key_number,
    find_highest_key_number, is_newer_than_stored, is_possible_key_number,
    put_confirmed_keys_back, refuse_older_key, require_current_key,
};
use super::{AddWorkspaceDeviceRequest, ChangeWorkspaceKeyRequest};
use crate::workspaces::shared::{
    SealedWorkspaceKey, WorkspaceState, is_workspace_member, name_member,
    name_workspace, require_device_access, require_workspace_member,
};

pub use self::key_numbers::MOST_KEY_CHANGES_A_DAY;
pub use self::returned_access::{
    AccessMarks, HandedKey, ReturnedAccess, collect_returned_access,
    has_two_new_keys, take_returned_access, take_returned_workspace,
};

const FOREIGN_KEY: &str =
    "a new key belongs to another workspace or change of its key";
const IMPOSSIBLE_KEY: &str = "no workspace key was changed that often";
const OTHER_GENERATION: &str = "the workspace key was changed meanwhile";
const OTHER_MEMBERS: &str = "the devices of the workspace changed meanwhile";

pub fn add_device(
    state: &mut impl WorkspaceState,
    caller_id: &DeviceId,
    workspace_id: WorkspaceId,
    wanted: &AddWorkspaceDeviceRequest,
    now: DateTime<Utc>,
) -> Result<Change<()>, Refusal> {
    require_workspace_member(state, caller_id, workspace_id)?;
    let sealed_key = &wanted.sealed_workspace_key;
    if sealed_key.workspace_id != workspace_id {
        return Err(Refusal::Invalid(
            "the sealed key belongs to another workspace".to_owned(),
        ));
    }
    if !is_possible_key_number(sealed_key.generation) {
        return Err(Refusal::Invalid(IMPOSSIBLE_KEY.to_owned()));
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
        return renew_own_key(state, caller_id, sealed_key, now);
    }
    require_current_key(state, sealed_key)?;
    grant_workspace(state, caller_id, device_id, sealed_key)?;
    state.workspace_book_mut().mark_key_unread(device_id);
    Ok(record_added_device(state, device_id, workspace_id))
}

fn renew_own_key(
    state: &mut impl WorkspaceState,
    caller_id: &DeviceId,
    sealed_key: &SealedWorkspaceKey,
    now: DateTime<Utc>,
) -> Result<Change<()>, Refusal> {
    let workspace_id = sealed_key.workspace_id;
    refuse_older_key(state, caller_id, sealed_key)?;
    let is_confirmed_only = confirms_handed_key(state, caller_id, sealed_key);
    let highest = find_highest_key_number(state, workspace_id);
    let raised_by = sealed_key.generation.saturating_sub(highest);
    count_key_changes(state, caller_id, workspace_id, raised_by, now)?;

    grant_workspace(state, caller_id, caller_id, sealed_key)?;
    if is_confirmed_only {
        return Ok(Change::saved_without_record(()));
    }
    Ok(record_added_device(state, caller_id, workspace_id))
}

fn record_added_device(
    state: &impl WorkspaceState,
    device_id: &DeviceId,
    workspace_id: WorkspaceId,
) -> Change<()> {
    let event_text = format!(
        "Added {} to workspace {}",
        name_member(state, device_id),
        name_workspace(state, workspace_id)
    );
    Change::recorded((), ChangeTopic::Workspaces, event_text)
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
    let next_generation = wanted.expected_generation.saturating_add(1);
    if !is_possible_key_number(next_generation) {
        return Err(Refusal::Invalid(IMPOSSIBLE_KEY.to_owned()));
    }
    let highest = find_highest_key_number(state, workspace_id);
    let raised_by = next_generation.saturating_sub(highest).max(1);
    count_key_changes(state, caller_id, workspace_id, raised_by, now)?;
    let agreed = find_agreed_key_number(state, workspace_id);
    if agreed.is_some_and(|agreed| wanted.expected_generation < agreed) {
        return Err(Refusal::Conflict(OTHER_GENERATION.to_owned()));
    }
    let has_foreign_key = wanted.new_keys.iter().any(|new_key| {
        let sealed_key = &new_key.sealed_workspace_key;
        sealed_key.workspace_id != workspace_id
            || sealed_key.generation != next_generation
    });
    if has_foreign_key {
        return Err(Refusal::Invalid(FOREIGN_KEY.to_owned()));
    }
    require_every_member(state, caller_id, workspace_id, wanted)?;

    for new_key in &wanted.new_keys {
        let device_id = &new_key.device_id;
        let sealed_key = &new_key.sealed_workspace_key;
        grant_workspace(state, caller_id, device_id, sealed_key)?;
        state.workspace_book_mut().mark_key_unread(device_id);
    }
    state.workspace_book_mut().stop_asking_for_key(workspace_id);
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
        put_confirmed_keys_back(state, *workspace_id);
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
    grant_workspace(state, approver_id, joined_id, sealed_key)
}

fn grant_workspace(
    state: &mut impl WorkspaceState,
    giver_id: &DeviceId,
    device_id: &DeviceId,
    sealed_key: &SealedWorkspaceKey,
) -> Result<(), Refusal> {
    let workspace_id = sealed_key.workspace_id;
    if !state.workspace_book().contains(workspace_id) {
        return Err(Refusal::NotFound("the workspace"));
    }
    state.let_in(device_id, workspace_id, &sealed_key.membership_proof)?;
    let book = state.workspace_book_mut();
    book.store_key(device_id, sealed_key, giver_id);
    Ok(())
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
