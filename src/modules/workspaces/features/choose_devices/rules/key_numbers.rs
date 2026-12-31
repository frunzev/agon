use agon_shared::encryption::LONGEST_KEY_CHAIN;
use agon_shared::ids::{DeviceId, WorkspaceId};
use agon_shared::refusals::Refusal;
use chrono::{DateTime, TimeDelta, Utc};

use crate::workspaces::shared::{SealedWorkspaceKey, WorkspaceState};

pub const MOST_KEY_CHANGES_A_DAY: usize = 32;
const ONE_DAY: TimeDelta = TimeDelta::days(1);
const TOO_MANY_CHANGES: &str =
    "this device changed the key of the workspace too often today";
const FIRST_IMPOSSIBLE_KEY_NUMBER: u64 = LONGEST_KEY_CHAIN as u64;

#[must_use]
pub fn is_possible_key_number(key_number: u64) -> bool {
    key_number < FIRST_IMPOSSIBLE_KEY_NUMBER
}

fn find_standing_key<'state>(
    state: &'state impl WorkspaceState,
    holder_id: &DeviceId,
    workspace_id: WorkspaceId,
) -> Option<&'state SealedWorkspaceKey> {
    let book = state.workspace_book();
    let stored = book.find_key(holder_id, workspace_id)?;
    let giver = book.find_key_giver(holder_id, workspace_id);
    let has_present_giver = giver.is_none_or(|giver_id| {
        giver_id == holder_id
            || state
                .find_member(giver_id)
                .is_some_and(|giver| giver.opens(workspace_id))
    });
    (has_present_giver && is_possible_key_number(stored.generation))
        .then_some(stored)
}

pub fn find_agreed_key_number(
    state: &impl WorkspaceState,
    workspace_id: WorkspaceId,
) -> Option<u64> {
    state
        .list_members()
        .into_iter()
        .filter(|member| member.opens(workspace_id))
        .filter_map(|client| find_standing_key(state, client.id, workspace_id))
        .map(|standing| standing.generation)
        .max()
}

pub fn find_highest_key_number(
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
        .map(|stored| stored.generation)
        .filter(|key_number| is_possible_key_number(*key_number))
        .max()
        .unwrap_or_default()
}

pub fn put_confirmed_keys_back(
    state: &mut impl WorkspaceState,
    workspace_id: WorkspaceId,
) {
    let mut confirmed_keys = Vec::new();
    let mut agreed = find_agreed_key_number(state, workspace_id);
    for member in state.list_members() {
        let book = state.workspace_book();
        let confirmed = book.find_confirmed_key(member.id, workspace_id);
        let is_present = !member.is_revoked && member.is_in(workspace_id);
        let Some(confirmed) = confirmed.filter(|_| is_present) else {
            continue;
        };
        if member.is_client {
            agreed = agreed.max(Some(confirmed.generation));
        }
        if find_standing_key(state, member.id, workspace_id).is_none() {
            confirmed_keys.push((member.id.clone(), confirmed.clone()));
        }
    }
    for (holder_id, confirmed) in confirmed_keys {
        let proof = &confirmed.membership_proof;
        if Some(confirmed.generation) == agreed
            && state.let_in(&holder_id, workspace_id, proof).is_ok()
        {
            let book = state.workspace_book_mut();
            book.store_key(&holder_id, &confirmed, &holder_id);
        }
    }
}

pub fn count_key_changes(
    state: &mut impl WorkspaceState,
    caller_id: &DeviceId,
    workspace_id: WorkspaceId,
    raised_by: u64,
    now: DateTime<Utc>,
) -> Result<(), Refusal> {
    if raised_by == 0 {
        return Ok(());
    }
    let a_day_ago = now - ONE_DAY;
    let book = state.workspace_book_mut();
    let changed = book.count_key_changes(caller_id, workspace_id, a_day_ago);
    let change_count = usize::try_from(raised_by).unwrap_or(usize::MAX);
    if changed.saturating_add(change_count) > MOST_KEY_CHANGES_A_DAY {
        return Err(Refusal::Conflict(TOO_MANY_CHANGES.to_owned()));
    }
    book.note_key_changes(
        caller_id,
        workspace_id,
        change_count,
        now,
        a_day_ago,
    );
    Ok(())
}

pub fn require_current_key(
    state: &impl WorkspaceState,
    offered: &SealedWorkspaceKey,
) -> Result<(), Refusal> {
    let workspace_id = offered.workspace_id;
    let is_current = match find_agreed_key_number(state, workspace_id) {
        Some(agreed) => offered.generation == agreed,
        None => {
            offered.generation <= find_highest_key_number(state, workspace_id)
        }
    };
    if is_current {
        return Ok(());
    }
    Err(Refusal::UnreadWorkspaceKey)
}

pub fn confirms_handed_key(
    state: &impl WorkspaceState,
    holder_id: &DeviceId,
    offered: &SealedWorkspaceKey,
) -> bool {
    let workspace_id = offered.workspace_id;
    let book = state.workspace_book();
    let giver = book.find_key_giver(holder_id, workspace_id);
    let standing = find_standing_key(state, holder_id, workspace_id);
    giver.is_some_and(|giver_id| giver_id != holder_id)
        && standing.is_some_and(|key| key.generation == offered.generation)
}

pub fn is_newer_than_stored(
    state: &impl WorkspaceState,
    device_id: &DeviceId,
    offered: &SealedWorkspaceKey,
) -> bool {
    find_standing_key(state, device_id, offered.workspace_id)
        .is_none_or(|standing| standing.generation < offered.generation)
}

pub fn refuse_older_key(
    state: &impl WorkspaceState,
    device_id: &DeviceId,
    offered: &SealedWorkspaceKey,
) -> Result<(), Refusal> {
    let standing = find_standing_key(state, device_id, offered.workspace_id);
    if standing.is_none_or(|key| key.generation <= offered.generation) {
        return Ok(());
    }
    Err(Refusal::UnreadWorkspaceKey)
}
