use agon_shared::ids::DeviceId;
use chrono::{DateTime, Utc};

use super::pairing_endings::{drop_joins, drop_open_pairings_of};
use super::request_ledger::Presence;
use super::server_group_changes::remove_revoked_member;
use super::stored_state::StoredState;
use crate::devices::shared::Device;
use crate::workspaces::ask_for_new_keys;

pub fn list_devices_with_presence(
    state: &StoredState,
    presence: &Presence,
) -> Vec<Device> {
    state
        .devices
        .values()
        .map(|device| apply_presence(device, presence))
        .collect()
}

pub fn keep_last_seen(state: &mut StoredState, presence: &Presence) {
    for device in list_devices_with_presence(state, presence) {
        state.devices.insert(device.id.clone(), device);
    }
}

fn apply_presence(device: &Device, presence: &Presence) -> Device {
    let last_seen = presence
        .get(&device.id)
        .map_or(device.last_seen, |seen_at| (*seen_at).max(device.last_seen));
    Device {
        last_seen,
        ..device.clone()
    }
}

pub fn withdraw_trust(
    state: &mut StoredState,
    device_id: &DeviceId,
    now: DateTime<Utc>,
) {
    if let Some(device) = state.devices.get_mut(device_id) {
        device.revoked = true;
        let left_workspaces = device.workspaces.clone();
        ask_for_new_keys(state, &left_workspaces);
    }
    state.workspace_book.forget_device(device_id);
    state.runners.remove(device_id);
    state.offline_devices.remove(device_id);
    drop_open_pairings_of(state, device_id);
    drop_joins(state, |join| &join.device_id() == device_id);
    remove_revoked_member(state, device_id, now);
}
