use agon_shared::encryption::DeviceIdentity;
use agon_shared::ids::DeviceId;
use orchestration_api::accounts::{RevokeDeviceRequest, revocation_statement};

#[must_use]
pub fn approve_revocation(
    identity: &DeviceIdentity,
    device_id: &DeviceId,
) -> RevokeDeviceRequest {
    RevokeDeviceRequest {
        approval_signature: identity.sign(&revocation_statement(device_id)),
    }
}
