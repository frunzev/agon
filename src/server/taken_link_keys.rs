use chrono::{DateTime, Utc};
use orchestration_core::identifiers::DeviceId;
use orchestration_core::peer_address::{
    NO_COURIER, PeerAddress, SignedPeerAddress,
};
use orchestration_core::server_group::ServerMember;

use crate::error::ServerError;
use crate::known_callers::list_joining_addresses;
use crate::stored_state::StoredState;

pub fn refuse_taken_device_keys(
    state: &StoredState,
    owner_id: &DeviceId,
    address: &PeerAddress,
    now: DateTime<Utc>,
) -> Result<(), ServerError> {
    for reserved in list_reserved_addresses(state, now) {
        if &reserved.device_id != owner_id {
            refuse_shared_key(&reserved.address, address)?;
        }
    }
    for member in &state.server_group.members {
        refuse_shared_key(&member.address, address)?;
    }
    Ok(())
}

pub fn refuse_taken_server_keys(
    state: &StoredState,
    candidate: &ServerMember,
    now: DateTime<Utc>,
) -> Result<(), ServerError> {
    let owner_id = &candidate.membership.device_id;
    for reserved in list_reserved_addresses(state, now) {
        refuse_shared_key(&reserved.address, &candidate.address)?;
    }
    for member in &state.server_group.members {
        if &member.membership.device_id != owner_id {
            refuse_shared_key(&member.address, &candidate.address)?;
        }
    }
    Ok(())
}

fn list_reserved_addresses(
    state: &StoredState,
    now: DateTime<Utc>,
) -> Vec<&SignedPeerAddress> {
    let mut reserved_addresses = list_joining_addresses(state, now);
    for device in state.devices.values() {
        reserved_addresses.extend(&device.peer_address);
    }
    reserved_addresses
}

fn refuse_shared_key(
    known: &PeerAddress,
    offered: &PeerAddress,
) -> Result<(), ServerError> {
    let shares_courier = offered.courier_public_key != NO_COURIER
        && known.courier_public_key == offered.courier_public_key;
    let shares_a_key = known.endpoint_public_key
        == offered.endpoint_public_key
        || known.door_public_key == offered.door_public_key
        || shares_courier;
    if shares_a_key {
        return Err(ServerError::Conflict(
            "another device already uses these link keys".to_owned(),
        ));
    }
    Ok(())
}
