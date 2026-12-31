use agon_shared::answering::{
    PathValue, ServerError, SignedRequest, parse_json_body,
};
use agon_shared::changes::{Change, ChangeTopic};
use agon_shared::ids::DeviceId;
use axum::Json;
use axum::extract::State;
use chrono::{DateTime, Utc};

use super::revoking_right::require_revoking_right;
use crate::devices::shared::{
    Device, RevokeDeviceRequest, SharedServer, SignedRevocation, StoredState,
    refuse_active_host, signing_key_of, withdraw_trust,
};
use crate::tasks::stop_work_of;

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
    let signed_revocation = SignedRevocation {
        device_id: target_id.clone(),
        revoked_by: revoker_id.clone(),
        approval_signature: revoke_request.approval_signature.clone(),
        kept_devices: revoke_request.kept_devices.clone(),
    };
    let target = state
        .devices
        .get(target_id)
        .ok_or(ServerError::NotFound("the device"))?;
    if target.revoked {
        return Err(ServerError::Conflict(
            "the device is already revoked".to_owned(),
        ));
    }
    require_revoking_right(state, revoker_id, target_id)?;
    refuse_active_host(state, target_id)?;
    if !signed_revocation.is_signed_with(&revoker_key) {
        return Err(ServerError::Forbidden(
            "the revocation approval does not verify",
        ));
    }

    let revoked = Device {
        revoked: true,
        ..target.clone()
    };
    withdraw_trust(state, target_id, now);
    state
        .signed_revocations
        .insert(target_id.clone(), signed_revocation);
    let stopped_work = stop_work_of(state, target_id, now);

    let event_text = format!("Revoked {}", revoked.name);
    let topic = ChangeTopic::Devices;
    if stopped_work.is_empty() {
        return Ok(Change::recorded(revoked, topic, event_text));
    }
    let detail = stopped_work.to_string();
    Ok(Change::recorded_with_detail(
        revoked, topic, event_text, detail,
    ))
}
