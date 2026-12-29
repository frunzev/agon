use chrono::{DateTime, TimeDelta, Utc};
use orchestration_core::identifiers::DeviceId;
use orchestration_core::peer_address::{PeerAddress, SignedPeerAddress};
use orchestration_security::pairing::PairingCode;

use crate::stored_state::StoredState;

const JOINER_LIFETIME: TimeDelta = TimeDelta::minutes(10);
const KEEPER_FAREWELL: TimeDelta = TimeDelta::minutes(10);

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KnownCallers {
    pub addresses: Vec<PeerAddress>,
    pub open_codes: Vec<PairingCode>,
}

#[must_use]
pub fn list_known_callers(
    state: &StoredState,
    now: DateTime<Utc>,
) -> KnownCallers {
    let mut addresses = Vec::new();
    for device in state.devices.values() {
        if let Some(signed) = &device.peer_address
            && (!device.revoked || must_hear_removal(state, &device.id, now))
        {
            addresses.push(signed.address.clone());
        }
    }
    for signed in list_joining_addresses(state, now) {
        addresses.push(signed.address.clone());
    }

    let mut open_codes = Vec::new();
    for record in state.pairing_sessions.values() {
        let is_ready = record.approver_commitment.is_some();
        let is_used = record.join_id.is_some();
        if is_ready && !is_used && !record.session.is_expired(now) {
            open_codes.push(record.session.code.clone());
        }
    }
    KnownCallers {
        addresses,
        open_codes,
    }
}

fn must_hear_removal(
    state: &StoredState,
    device_id: &DeviceId,
    now: DateTime<Utc>,
) -> bool {
    let removed_at = state.removed_keepers.get(device_id);
    removed_at.is_some_and(|removed_at| {
        now.signed_duration_since(*removed_at) < KEEPER_FAREWELL
    })
}

pub fn list_joining_addresses(
    state: &StoredState,
    now: DateTime<Utc>,
) -> Vec<&SignedPeerAddress> {
    let mut joining_addresses = Vec::new();
    for join in state.joins.values() {
        let age = now.signed_duration_since(join.session.started_at);
        if let Some(signed) = &join.registration.peer_address
            && !join.is_approved()
            && age < JOINER_LIFETIME
        {
            joining_addresses.push(signed);
        }
    }
    joining_addresses
}
