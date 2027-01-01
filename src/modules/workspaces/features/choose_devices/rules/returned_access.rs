use std::collections::{BTreeMap, BTreeSet};

use agon_shared::ids::{DeviceId, WorkspaceId};
use serde::{Deserialize, Serialize};

use super::key_numbers::{find_highest_key_number, is_possible_key_number};
use super::{grant_workspace, remove_device};
use crate::workspaces::shared::{
    SealedWorkspaceKey, Workspace, WorkspaceState, is_workspace_member,
};

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct AccessMarks {
    members: BTreeMap<WorkspaceId, BTreeSet<DeviceId>>,
    key_numbers: BTreeMap<WorkspaceId, u64>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct HandedKey {
    pub holder_id: DeviceId,
    pub giver_id: DeviceId,
    pub sealed_key: SealedWorkspaceKey,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReturnedAccess {
    pub workspace_id: WorkspaceId,
    pub keys: Vec<HandedKey>,
    pub left_devices: BTreeSet<DeviceId>,
}

impl AccessMarks {
    pub fn of(state: &impl WorkspaceState) -> Self {
        let mut marks = Self::default();
        for workspace in state.workspace_book().list() {
            let members = list_present_members(state, workspace.id);
            let key_number = find_highest_key_number(state, workspace.id);
            marks.members.insert(workspace.id, members);
            marks.key_numbers.insert(workspace.id, key_number);
        }
        marks
    }

    fn knows(&self, workspace_id: WorkspaceId) -> bool {
        self.members.contains_key(&workspace_id)
    }

    fn was_member(
        &self,
        device_id: &DeviceId,
        workspace_id: WorkspaceId,
    ) -> bool {
        self.members
            .get(&workspace_id)
            .is_some_and(|members| members.contains(device_id))
    }

    fn has_changed_key(
        &self,
        state: &impl WorkspaceState,
        workspace_id: WorkspaceId,
    ) -> bool {
        self.key_numbers
            .get(&workspace_id)
            .is_some_and(|key_number| {
                find_highest_key_number(state, workspace_id) > *key_number
            })
    }
}

pub fn has_two_new_keys(
    own: &impl WorkspaceState,
    other: &impl WorkspaceState,
    marks: &AccessMarks,
) -> bool {
    marks.key_numbers.keys().any(|workspace_id| {
        marks.has_changed_key(own, *workspace_id)
            && marks.has_changed_key(other, *workspace_id)
    })
}

pub fn collect_returned_access(
    own: &impl WorkspaceState,
    other: &impl WorkspaceState,
    marks: &AccessMarks,
) -> Vec<ReturnedAccess> {
    let mut returned = Vec::new();
    for workspace in own.workspace_book().list() {
        let access = ReturnedAccess {
            workspace_id: workspace.id,
            keys: collect_new_keys(own, other, marks, workspace.id),
            left_devices: list_left_devices(own, other, marks, workspace.id),
        };
        if !access.keys.is_empty() || !access.left_devices.is_empty() {
            returned.push(access);
        }
    }
    returned
}

pub fn take_returned_workspace(
    state: &mut impl WorkspaceState,
    caller_id: &DeviceId,
    workspace: Workspace,
) -> bool {
    let is_known = state.workspace_book().contains(workspace.id);
    if is_known && !is_workspace_member(state, caller_id, workspace.id) {
        return false;
    }
    state.workspace_book_mut().add(workspace);
    true
}

pub fn take_returned_access(
    state: &mut impl WorkspaceState,
    caller_id: &DeviceId,
    marks: &AccessMarks,
    access: &ReturnedAccess,
) -> bool {
    let workspace_id = access.workspace_id;
    let is_new = !marks.knows(workspace_id);
    let may_change =
        is_new || is_workspace_member(state, caller_id, workspace_id);
    if !state.workspace_book().contains(workspace_id) || !may_change {
        return false;
    }
    let has_other_key = marks.has_changed_key(state, workspace_id);
    let mut is_taken = access.keys.is_empty() || !has_other_key;
    for device_id in &access.left_devices {
        is_taken &= take_out(state, caller_id, marks, workspace_id, device_id);
    }
    if has_other_key {
        return is_taken;
    }
    for handed in &access.keys {
        is_taken &= take_key(state, marks, workspace_id, handed);
    }
    is_taken
}

fn take_out(
    state: &mut impl WorkspaceState,
    caller_id: &DeviceId,
    marks: &AccessMarks,
    workspace_id: WorkspaceId,
    device_id: &DeviceId,
) -> bool {
    if !is_workspace_member(state, device_id, workspace_id) {
        return true;
    }
    marks.was_member(device_id, workspace_id)
        && remove_device(state, caller_id, workspace_id, device_id).is_ok()
}

fn take_key(
    state: &mut impl WorkspaceState,
    marks: &AccessMarks,
    workspace_id: WorkspaceId,
    handed: &HandedKey,
) -> bool {
    let sealed_key = &handed.sealed_key;
    let holder_id = &handed.holder_id;
    let was_taken_out = marks.was_member(holder_id, workspace_id)
        && !is_workspace_member(state, holder_id, workspace_id);
    let is_present =
        |device_id: &DeviceId| is_present_device(state, device_id);
    let is_from_client = state
        .find_member(&handed.giver_id)
        .is_some_and(|giver| giver.is_client && !giver.is_revoked);
    let is_newer = state
        .workspace_book()
        .find_key(holder_id, workspace_id)
        .is_none_or(|stored| stored.generation < sealed_key.generation);
    let is_allowed = sealed_key.workspace_id == workspace_id
        && is_possible_key_number(sealed_key.generation)
        && is_present(holder_id)
        && is_from_client
        && is_newer
        && !was_taken_out;
    if !is_allowed {
        return false;
    }
    let granted =
        grant_workspace(state, &handed.giver_id, holder_id, sealed_key);
    state.workspace_book_mut().mark_key_unread(holder_id);
    granted.is_ok()
}

fn collect_new_keys(
    own: &impl WorkspaceState,
    other: &impl WorkspaceState,
    marks: &AccessMarks,
    workspace_id: WorkspaceId,
) -> Vec<HandedKey> {
    let has_changed_key = marks.has_changed_key(own, workspace_id);
    let newest = find_highest_key_number(own, workspace_id);
    let mut new_keys = Vec::new();
    for holder_id in list_present_members(own, workspace_id) {
        let book = own.workspace_book();
        let Some(sealed_key) = book.find_key(&holder_id, workspace_id) else {
            continue;
        };
        let is_new = !marks.was_member(&holder_id, workspace_id)
            || (has_changed_key && sealed_key.generation == newest);
        let held = other.workspace_book().find_key(&holder_id, workspace_id);
        if !is_new || held == Some(sealed_key) {
            continue;
        }
        let giver = book.find_key_giver(&holder_id, workspace_id);
        new_keys.push(HandedKey {
            giver_id: giver.unwrap_or(&holder_id).clone(),
            sealed_key: sealed_key.clone(),
            holder_id,
        });
    }
    new_keys
}

fn list_left_devices(
    own: &impl WorkspaceState,
    other: &impl WorkspaceState,
    marks: &AccessMarks,
    workspace_id: WorkspaceId,
) -> BTreeSet<DeviceId> {
    let Some(earlier_members) = marks.members.get(&workspace_id) else {
        return BTreeSet::new();
    };
    earlier_members
        .iter()
        .filter(|device_id| is_present_device(own, device_id))
        .filter(|device_id| !is_workspace_member(own, device_id, workspace_id))
        .filter(|device_id| {
            is_workspace_member(other, device_id, workspace_id)
        })
        .cloned()
        .collect()
}

fn list_present_members(
    state: &impl WorkspaceState,
    workspace_id: WorkspaceId,
) -> BTreeSet<DeviceId> {
    state
        .list_members()
        .into_iter()
        .filter(|member| !member.is_revoked && member.is_in(workspace_id))
        .map(|member| member.id.clone())
        .collect()
}

fn is_present_device(
    state: &impl WorkspaceState,
    device_id: &DeviceId,
) -> bool {
    state
        .find_member(device_id)
        .is_some_and(|device| !device.is_revoked)
}
