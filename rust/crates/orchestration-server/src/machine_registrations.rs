use chrono::{DateTime, Utc};
use orchestration_core::device::Device;
use orchestration_core::identifiers::DeviceId;
use orchestration_security::machine_fingerprints::is_machine_fingerprint;

use crate::devices::withdraw_trust;
use crate::error::ServerError;
use crate::runners::PresenceWatch;
use crate::server_group_changes::hosts_active_server;
use crate::stored_state::StoredState;

pub fn require_valid_fingerprint(
    fingerprint: Option<&str>,
) -> Result<(), ServerError> {
    if fingerprint.is_none_or(is_machine_fingerprint) {
        return Ok(());
    }
    Err(ServerError::Invalid(
        "the machine fingerprint is malformed".to_owned(),
    ))
}

pub fn refuse_foreign_fingerprint(
    state: &StoredState,
    device_id: &DeviceId,
    fingerprint: Option<&str>,
) -> Result<(), ServerError> {
    if fingerprint.is_none() {
        return Ok(());
    }
    let mut owner_ids = Vec::new();
    for device in state.devices.values() {
        if device.machine_fingerprint.as_deref() == fingerprint {
            owner_ids.push(&device.id);
        }
    }
    if owner_ids.is_empty() || owner_ids.contains(&device_id) {
        return Ok(());
    }
    Err(ServerError::Conflict(
        "another device already has this machine fingerprint".to_owned(),
    ))
}

fn list_registrations_of_machine<'state>(
    state: &'state StoredState,
    fingerprint: Option<&str>,
) -> Vec<&'state Device> {
    if fingerprint.is_none() {
        return Vec::new();
    }
    state
        .devices
        .values()
        .filter(|device| !device.revoked)
        .filter(|device| device.machine_fingerprint.as_deref() == fingerprint)
        .collect()
}

pub fn name_earlier_registration(
    state: &StoredState,
    fingerprint: Option<&str>,
) -> Option<String> {
    list_registrations_of_machine(state, fingerprint)
        .first()
        .map(|device| device.name.clone())
}

pub fn refuse_machine_in_use(
    state: &StoredState,
    fingerprint: Option<&str>,
    approver_id: &DeviceId,
    watch: &PresenceWatch<'_>,
) -> Result<(), ServerError> {
    for device in list_registrations_of_machine(state, fingerprint) {
        let is_in_use = &device.id == approver_id
            || watch.is_present(&device.id)
            || hosts_active_server(state, &device.id);
        if is_in_use {
            return Err(ServerError::Conflict(format!(
                "this device is already paired as {}; if you reinstalled it, \
                 try again in a minute",
                device.name
            )));
        }
    }
    Ok(())
}

pub fn replace_earlier_registrations(
    state: &mut StoredState,
    fingerprint: Option<&str>,
    now: DateTime<Utc>,
) {
    let mut replaced_ids = Vec::new();
    for device in list_registrations_of_machine(state, fingerprint) {
        replaced_ids.push(device.id.clone());
    }
    for device_id in replaced_ids {
        withdraw_trust(state, &device_id, now);
    }
}
