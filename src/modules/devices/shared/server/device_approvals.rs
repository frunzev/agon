use agon_shared::answering::ServerError;
use agon_shared::encryption::REQUEST_TIMESTAMP_WINDOW;
use chrono::{DateTime, Utc};

use crate::devices::shared::{
    Device, DeviceGrant, GrantedDevice, verify_device_grant,
};

pub fn let_in_by(
    approver_key: &[u8],
    device: Device,
    grant: &DeviceGrant,
    now: DateTime<Utc>,
) -> Result<Device, ServerError> {
    let is_approved = grant.approver_signing_public_key == approver_key
        && verify_device_grant(grant, &GrantedDevice::from(&device)).is_ok();
    if !is_approved {
        return Err(ServerError::Forbidden(
            "the approval of the device does not verify",
        ));
    }
    if grant.granted_at > find_latest_grant_time(&device, now) {
        return Err(ServerError::Forbidden(
            "the approval of the device is dated in the future",
        ));
    }
    Ok(Device {
        grant: Some(grant.clone()),
        ..device
    })
}

fn find_latest_grant_time(
    device: &Device,
    now: DateTime<Utc>,
) -> DateTime<Utc> {
    let earlier = device.grant.as_ref().map(|known| known.granted_at);
    earlier
        .map_or(now, |earlier| earlier.max(now))
        .checked_add_signed(REQUEST_TIMESTAMP_WINDOW)
        .unwrap_or(DateTime::<Utc>::MAX_UTC)
}
