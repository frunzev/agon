use agon_modules::workspaces::{refuse_last_client, require_device_access};
use agon_shared::answering::{
    PathValue, ServerError, SignedRequest, parse_json_body,
};
use agon_shared::changes::{Change, ChangeTopic};
use agon_shared::ids::DeviceId;
use axum::Json;
use axum::extract::State;
use orchestration_api::accounts::ChangeDeviceRoleRequest;
use orchestration_core::device::{Device, DeviceKind, DeviceRole};
use orchestration_core::device_grant::DeviceGrant;

use crate::device_approvals::let_in_by;
use crate::device_registration::{describe_role, signing_key_of};
use crate::lost_steps::find_steps_held_by;
use crate::server::SharedServer;
use crate::stored_state::StoredState;

pub async fn change_device_role(
    State(server): State<SharedServer>,
    PathValue(device_text): PathValue<String>,
    request: SignedRequest,
) -> Result<Json<Device>, ServerError> {
    request.caller.require_client()?;
    let role_request: ChangeDeviceRoleRequest =
        parse_json_body(&request.body)?;
    let device_id = DeviceId(device_text);
    let caller_id = &request.caller.device_id;
    let changed = server.apply(caller_id, |state, _now| {
        change_role(state, caller_id, &device_id, &role_request)
    })?;
    Ok(Json(changed))
}

fn change_role(
    state: &mut StoredState,
    changer_id: &DeviceId,
    device_id: &DeviceId,
    role_request: &ChangeDeviceRoleRequest,
) -> Result<Change<Device>, ServerError> {
    let role = role_request.role;
    let changer_key = signing_key_of(state, changer_id)
        .ok_or(ServerError::Forbidden("the changing device is not trusted"))?;
    let device = state
        .devices
        .get(device_id)
        .filter(|device| !device.revoked)
        .ok_or(ServerError::NotFound("the device"))?
        .clone();
    require_device_access(state, changer_id, device_id)?;
    require_newer_grant(&device, &role_request.grant)?;
    if role != device.role {
        refuse_impossible_role(state, &device, role)?;
    }

    let changed = let_in_by(
        &changer_key,
        Device { role, ..device },
        &role_request.grant,
    )?;
    state.devices.insert(device_id.clone(), changed.clone());
    if role == DeviceRole::Client {
        state.runners.remove(device_id);
        state.offline_devices.remove(device_id);
    }
    let event_text = format!("Made {} {}", changed.name, describe_role(role));
    Ok(Change::recorded(changed, ChangeTopic::Devices, event_text))
}

fn refuse_impossible_role(
    state: &StoredState,
    device: &Device,
    role: DeviceRole,
) -> Result<(), ServerError> {
    match role {
        DeviceRole::Client => refuse_busy_runner(state, device),
        DeviceRole::Runner => {
            require_computer(device)?;
            refuse_needed_client(state, device)
        }
        DeviceRole::ClientAndRunner => require_computer(device),
    }
}

fn require_newer_grant(
    device: &Device,
    grant: &DeviceGrant,
) -> Result<(), ServerError> {
    let is_newer = device
        .grant
        .as_ref()
        .is_none_or(|known| grant.granted_at > known.granted_at);
    if is_newer {
        return Ok(());
    }
    Err(ServerError::Conflict(
        "the device has a newer approval".to_owned(),
    ))
}

fn require_computer(device: &Device) -> Result<(), ServerError> {
    if device.kind == DeviceKind::Computer {
        return Ok(());
    }
    Err(ServerError::Conflict(
        "a phone can only be a client".to_owned(),
    ))
}

fn refuse_busy_runner(
    state: &StoredState,
    device: &Device,
) -> Result<(), ServerError> {
    let is_busy = state
        .runs
        .values()
        .any(|record| !find_steps_held_by(record, &device.id).is_empty());
    if is_busy {
        return Err(ServerError::Conflict(format!(
            "{} is working on a task; wait for it or stop it first",
            device.name
        )));
    }
    Ok(())
}

fn has_other_client(state: &StoredState, device_id: &DeviceId) -> bool {
    state.devices.values().any(|device| {
        !device.revoked
            && device.role != DeviceRole::Runner
            && device.id != *device_id
    })
}

fn refuse_needed_client(
    state: &StoredState,
    device: &Device,
) -> Result<(), ServerError> {
    if !has_other_client(state, &device.id) {
        return Err(ServerError::Conflict(format!(
            "{} is the only client, so it stays one",
            device.name
        )));
    }
    for workspace_id in &device.workspaces {
        refuse_last_client(state, &device.id, *workspace_id)?;
    }

    let keeps_server = state
        .server_group
        .find_member_of_device(&device.id)
        .is_some()
        || state.requested_backups.contains(&device.id);
    if keeps_server {
        return Err(ServerError::Conflict(format!(
            "{} keeps the app server, so it stays a client",
            device.name
        )));
    }
    Ok(())
}
