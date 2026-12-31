use agon_shared::answering::ServerError;
use agon_shared::ids::DeviceId;

use super::left_out_log::collect_left_out_entries;
use super::replica_check::{refuse, verify_replica};
use crate::devices::shared::{StoredState, TrustRecord};

#[derive(Debug)]
pub struct AcceptedCopy {
    pub state: StoredState,
    pub trust: TrustRecord,
}

pub fn accept_copy(
    current: &StoredState,
    offered: StoredState,
    source_server_id: &DeviceId,
    trust: &TrustRecord,
) -> Result<AcceptedCopy, ServerError> {
    let learned = verify_replica(current, &offered, source_server_id, trust)?;
    let left_out_entries = collect_left_out_entries(current, &offered);
    let mut copied = Vec::new();
    for (device_id, device) in offered.devices {
        if device_id == device.id {
            copied.push(device);
        }
    }
    let judged = learned.judge_copied(copied);
    let devices = judged
        .into_iter()
        .map(|device| (device.id.clone(), device))
        .collect();
    let state = StoredState {
        devices,
        left_out_entries,
        ..offered
    };
    Ok(AcceptedCopy {
        state,
        trust: learned,
    })
}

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

#[must_use]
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

#[must_use]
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
