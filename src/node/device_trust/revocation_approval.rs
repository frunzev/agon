use orchestration_api::accounts::{RevokeDeviceRequest, revocation_statement};
use orchestration_core::identifiers::DeviceId;
use orchestration_security::identity::DeviceIdentity;

#[must_use]
pub fn approve_revocation(
    identity: &DeviceIdentity,
    device_id: &DeviceId,
) -> RevokeDeviceRequest {
    RevokeDeviceRequest {
        approval_signature: identity.sign(&revocation_statement(device_id)),
    }
}
