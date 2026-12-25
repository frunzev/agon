use orchestration_core::device::Device;
use orchestration_core::identifiers::DeviceId;
use orchestration_security::machine_fingerprints::is_machine_fingerprint;

use crate::devices::withdraw_trust;
use crate::error::ServerError;
use crate::runners::PresenceWatch;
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

pub fn list_registrations_of_machine<'state>(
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
) {
    let mut replaced_ids = Vec::new();
    for device in list_registrations_of_machine(state, fingerprint) {
        replaced_ids.push(device.id.clone());
    }
    for device_id in replaced_ids {
        withdraw_trust(state, &device_id);
    }
}

fn hosts_active_server(state: &StoredState, device_id: &DeviceId) -> bool {
    let member = state.server_group.find_member_of_device(device_id);
    member.is_some_and(|member| {
        Some(&member.membership.server_id)
            == state.server_group.active_server_id()
    })
}
