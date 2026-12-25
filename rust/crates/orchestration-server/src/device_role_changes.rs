use axum::Json;
use axum::extract::State;
use orchestration_api::accounts::ChangeDeviceRoleRequest;
use orchestration_api::updates::ChangeTopic;
use orchestration_core::device::{Device, DeviceKind, DeviceRole};
use orchestration_core::identifiers::DeviceId;

use crate::authentication::SignedRequest;
use crate::change::Change;
use crate::device_registration::describe_role;
use crate::error::ServerError;
use crate::extractors::{PathValue, parse_json_body};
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
        change_role(state, &device_id, role_request.role)
    })?;
    Ok(Json(changed))
}

fn change_role(
    state: &mut StoredState,
    device_id: &DeviceId,
    role: DeviceRole,
) -> Result<Change<Device>, ServerError> {
    let device = state
        .devices
        .get(device_id)
        .filter(|device| !device.revoked)
        .ok_or(ServerError::NotFound("the device"))?
        .clone();
    if device.role == role {
        return Ok(Change::unchanged(device));
    }
    match role {
        DeviceRole::Client => refuse_busy_runner(state, &device)?,
        DeviceRole::Runner => {
            require_computer(&device)?;
            refuse_needed_client(state, &device)?;
        }
        DeviceRole::ClientAndRunner => require_computer(&device)?,
    }

    let changed = Device { role, ..device };
    state.devices.insert(device_id.clone(), changed.clone());
    if role == DeviceRole::Client {
        state.runners.remove(device_id);
        state.offline_devices.remove(device_id);
    }
    let event_text = format!("Made {} {}", changed.name, describe_role(role));
    Ok(Change::recorded(changed, ChangeTopic::Devices, event_text))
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

fn refuse_needed_client(
    state: &StoredState,
    device: &Device,
) -> Result<(), ServerError> {
    let has_other_client = state.devices.values().any(|other| {
        other.id != device.id
            && !other.revoked
            && other.role != DeviceRole::Runner
    });
    if !has_other_client {
        return Err(ServerError::Conflict(format!(
            "{} is the only client, so it stays one",
            device.name
        )));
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
