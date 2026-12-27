use chrono::{DateTime, Utc};
use orchestration_core::device::{Device, DeviceRole};
use orchestration_security::identity::DeviceIdentity;

use super::sign_newer_grant;
use crate::node_error::NodeError;

pub fn renew_founder_grant(
    identity: &DeviceIdentity,
    saved_device: &Device,
    now: DateTime<Utc>,
) -> Result<Device, NodeError> {
    let own = identity.public_identity();
    let is_own_device = saved_device.id == own.device_id
        && saved_device.signing_public_key == own.signing_public_key
        && saved_device.sealing_public_key == own.sealing_public_key;
    let is_founder = saved_device.approved_by.is_none()
        && saved_device.role != DeviceRole::Runner
        && !saved_device.revoked;
    if !is_own_device || !is_founder {
        return Err(NodeError::NotLetIn);
    }

    Ok(Device {
        grant: Some(sign_newer_grant(identity, saved_device, now)),
        ..saved_device.clone()
    })
}
