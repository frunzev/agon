use axum::Json;
use axum::extract::State;
use chrono::{DateTime, Utc};
use orchestration_api::accounts::PublishPeerAddressRequest;
use orchestration_api::updates::ChangeTopic;
use orchestration_core::device::Device;
use orchestration_core::identifiers::DeviceId;
use orchestration_core::peer_address::{PeerAddress, SignedPeerAddress};
use orchestration_security::peer_address_check::check_peer_address;
use orchestration_security::peer_addresses::verify_peer_address;

use crate::authentication::SignedRequest;
use crate::change::Change;
use crate::device_registration::signing_key_of;
use crate::error::ServerError;
use crate::extractors::parse_json_body;
use crate::machine_registrations::{
    refuse_foreign_fingerprint, require_valid_fingerprint,
};
use crate::server::SharedServer;
use crate::stored_state::StoredState;
use crate::taken_link_keys::refuse_taken_device_keys;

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
    device.peer_address = Some(signed_address.clone());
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
