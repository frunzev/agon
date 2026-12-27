use orchestration_core::identifiers::DeviceId;
use orchestration_security::trust_record::TrustRecord;

use crate::error::ServerError;
use crate::replica_check::refuse;
use crate::stored_state::StoredState;

pub fn learn_from_copy(
    current: &StoredState,
    offered: &StoredState,
    trust: &TrustRecord,
) -> Result<TrustRecord, ServerError> {
    let mut learned = remember_revocations(current, trust);
    let listed = offered.devices.values().cloned().collect();
    learned.keep_proven(listed);

    if !list_returning_devices(offered, &learned).is_empty() {
        return Err(refuse("it brings back a removed device"));
    }
    let has_trusted_servers =
        offered.server_group.members.iter().all(|member| {
            learned.is_trusted_client(&member.membership.device_id)
        });
    if !has_trusted_servers {
        return Err(refuse("an app server runs on an untrusted device"));
    }
    Ok(learned)
}

pub fn remember_revocations(
    current: &StoredState,
    trust: &TrustRecord,
) -> TrustRecord {
    let mut remembered = trust.clone();
    for device in current.devices.values() {
        if device.revoked {
            remembered.remove(&device.id);
        }
    }
    remembered
}

pub fn list_returning_devices(
    offered: &StoredState,
    trust: &TrustRecord,
) -> Vec<DeviceId> {
    let mut returning_devices = Vec::new();
    for device in offered.devices.values() {
        if !device.revoked && trust.is_removed(&device.id) {
            returning_devices.push(device.id.clone());
        }
    }
    returning_devices
}
