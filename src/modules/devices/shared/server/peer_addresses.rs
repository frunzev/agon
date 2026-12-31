use agon_shared::answering::{ServerError, SignedRequest, parse_json_body};
use agon_shared::changes::{Change, ChangeTopic};
use agon_shared::ids::DeviceId;
use axum::Json;
use axum::extract::State;
use chrono::{DateTime, Utc};

use super::app_server::SharedServer;
use super::device_registration::signing_key_of;
use super::machine_registrations::{
    refuse_foreign_fingerprint, require_valid_fingerprint,
};
use super::stored_state::StoredState;
use super::taken_link_keys::refuse_taken_device_keys;
use crate::devices::shared::{
    Device, PeerAddress, PublishPeerAddressRequest, SignedPeerAddress,
    check_peer_address, verify_peer_address,
};

pub async fn publish_peer_address(
    State(server): State<SharedServer>,
    request: SignedRequest,
) -> Result<Json<Device>, ServerError> {
    let publish_request: PublishPeerAddressRequest =
        parse_json_body(&request.body)?;
    let caller_id = &request.caller.device_id;
    let device = server.apply(caller_id, |state, now| {
        store_peer_address(state, caller_id, &publish_request, now)
    })?;
    Ok(Json(device))
}

pub fn require_signed_address(
    signed_address: &SignedPeerAddress,
    signer_key: &[u8],
) -> Result<(), ServerError> {
    require_usable_address(&signed_address.address)?;
    verify_peer_address(signed_address, signer_key).map_err(|_| {
        ServerError::Invalid(
            "the peer address signature does not match".to_owned(),
        )
    })
}

pub fn require_usable_address(
    address: &PeerAddress,
) -> Result<(), ServerError> {
    check_peer_address(address)
        .map_err(|problem| ServerError::Invalid(problem.to_string()))
}

fn store_peer_address(
    state: &mut StoredState,
    caller_id: &DeviceId,
    publish_request: &PublishPeerAddressRequest,
    now: DateTime<Utc>,
) -> Result<Change<Device>, ServerError> {
    let signed_address = &publish_request.address;
    let fingerprint = &publish_request.machine_fingerprint;
    require_valid_fingerprint(fingerprint.as_deref())?;
    if &signed_address.device_id != caller_id {
        return Err(ServerError::Forbidden(
            "a device can only publish its own peer address",
        ));
    }
    let signer_key = signing_key_of(state, caller_id)
        .ok_or(ServerError::Forbidden("the device is not trusted"))?;
    require_signed_address(signed_address, &signer_key)?;
    refuse_taken_device_keys(state, caller_id, &signed_address.address, now)?;

    refuse_foreign_fingerprint(state, caller_id, fingerprint.as_deref())?;

    let device = state
        .devices
        .get_mut(caller_id)
        .ok_or(ServerError::NotFound("the device"))?;
    let is_outdated = device.peer_address.as_ref().is_some_and(|stored| {
        stored.published_at > signed_address.published_at
    });
    if is_outdated {
        return Err(ServerError::Conflict(
            "a newer address of this device is already known".to_owned(),
        ));
    }
    let is_known_address = device
        .peer_address
        .as_ref()
        .is_some_and(|stored| stored.address == signed_address.address);
    let is_known_machine =
        fingerprint.is_none() || &device.machine_fingerprint == fingerprint;
    device.peer_address = Some(signed_address.clone());
    if is_known_address && is_known_machine {
        return Ok(Change::saved_without_record(device.clone()));
    }
    if fingerprint.is_some() {
        device.machine_fingerprint.clone_from(fingerprint);
    }
    let event_text = format!("Published the peer address of {}", device.name);
    Ok(Change::recorded(
        device.clone(),
        ChangeTopic::Devices,
        event_text,
    ))
}
