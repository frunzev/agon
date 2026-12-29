use agon_shared::answering::ServerError;
use orchestration_core::device::Device;
use orchestration_core::device_grant::{DeviceGrant, GrantedDevice};
use orchestration_security::device_grants::verify_device_grant;

pub fn let_in_by(
    approver_key: &[u8],
    device: Device,
    grant: &DeviceGrant,
) -> Result<Device, ServerError> {
    let is_approved = grant.approver_signing_public_key == approver_key
        && verify_device_grant(grant, &GrantedDevice::from(&device)).is_ok();
    if !is_approved {
        return Err(ServerError::Forbidden(
            "the approval of the device does not verify",
        ));
    }
    Ok(Device {
        grant: Some(grant.clone()),
        ..device
    })
}
