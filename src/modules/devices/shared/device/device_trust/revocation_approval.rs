use std::collections::BTreeSet;

use agon_shared::encryption::DeviceIdentity;
use agon_shared::ids::DeviceId;

use crate::devices::shared::{
    RevokeDeviceRequest, keeping_revocation_statement,
};

#[must_use]
pub fn approve_revocation(
    identity: &DeviceIdentity,
    device_id: &DeviceId,
    kept_devices: BTreeSet<DeviceId>,
) -> RevokeDeviceRequest {
    let statement = keeping_revocation_statement(device_id, &kept_devices);
    RevokeDeviceRequest {
        approval_signature: identity.sign(&statement),
        kept_devices: Some(kept_devices),
    }
}
