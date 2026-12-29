use axum::Json;
use axum::extract::State;
use chrono::{DateTime, Utc};
use orchestration_api::accounts::{RevokeDeviceRequest, revocation_statement};
use orchestration_api::updates::ChangeTopic;
use orchestration_core::device::Device;
use orchestration_core::identifiers::DeviceId;
use orchestration_security::identity::verify_signature;

use crate::authentication::SignedRequest;
use crate::change::Change;
use crate::device_registration::signing_key_of;
use crate::error::ServerError;
use crate::extractors::{PathValue, parse_json_body};
use crate::pairing_endings::{drop_joins, drop_open_pairings_of};
use crate::request_ledger::Presence;
use crate::server::SharedServer;
use crate::server_group_changes::{refuse_active_host, remove_revoked_member};
use crate::stored_state::StoredState;
use crate::workspace_key_changes::ask_for_new_keys;

pub async fn list_devices(
    State(server): State<SharedServer>,
    request: SignedRequest,
) -> Result<Json<Vec<Device>>, ServerError> {
    let presence = server.presence_snapshot()?;
    let devices = server
        .read(|state| Ok(list_devices_with_presence(state, &presence)))?;
    let caller_id = &request.caller.device_id;
    let shown_devices = devices
        .into_iter()
        .map(|device| hide_foreign_fingerprint(device, caller_id))
        .collect();
    Ok(Json(shown_devices))
}

pub async fn revoke_device(
    State(server): State<SharedServer>,
    PathValue(device_text): PathValue<String>,
    request: SignedRequest,
) -> Result<Json<Device>, ServerError> {
    request.caller.require_client()?;
    let revoke_request: RevokeDeviceRequest = parse_json_body(&request.body)?;
    let target_id = DeviceId(device_text);
    let caller_id = &request.caller.device_id;
    let revoked = server.apply(caller_id, |state, now| {
        revoke(state, caller_id, &target_id, &revoke_request, now)
    })?;
    Ok(Json(revoked))
}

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

fn hide_foreign_fingerprint(device: Device, reader_id: &DeviceId) -> Device {
    if device.id == *reader_id {
        return device;
    }
    Device {
        machine_fingerprint: None,
        ..device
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

fn revoke(
    state: &mut StoredState,
    revoker_id: &DeviceId,
    target_id: &DeviceId,
    revoke_request: &RevokeDeviceRequest,
    now: DateTime<Utc>,
) -> Result<Change<Device>, ServerError> {
    if revoker_id == target_id {
        return Err(ServerError::Forbidden("a device cannot revoke itself"));
    }
    let revoker_key = signing_key_of(state, revoker_id)
        .ok_or(ServerError::Forbidden("the revoking device is not trusted"))?;
    let target = state
        .devices
        .get(target_id)
        .ok_or(ServerError::NotFound("the device"))?;
    if target.revoked {
        return Err(ServerError::Conflict(
            "the device is already revoked".to_owned(),
        ));
    }
    refuse_active_host(state, target_id)?;
    verify_signature(
        &revoker_key,
        &revocation_statement(target_id),
        &revoke_request.approval_signature,
    )
    .map_err(|_| {
        ServerError::Forbidden("the revocation approval does not verify")
    })?;

    let revoked = Device {
        revoked: true,
        ..target.clone()
    };
    withdraw_trust(state, target_id, now);
    let event_text = format!("Revoked {}", revoked.name);
    Ok(Change::recorded(revoked, ChangeTopic::Devices, event_text))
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
    state.workspace_keys.remove(device_id);
    state.unread_new_keys.remove(device_id);
    state.runners.remove(device_id);
    state.offline_devices.remove(device_id);
    drop_open_pairings_of(state, device_id);
    drop_joins(state, |join| &join.device_id() == device_id);
    remove_revoked_member(state, device_id, now);
}
