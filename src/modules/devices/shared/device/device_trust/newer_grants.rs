use agon_shared::encryption::DeviceIdentity;
use chrono::{DateTime, TimeDelta, Utc};

use crate::devices::shared::{
    Device, DeviceGrant, GrantedDevice, sign_device_grant,
};

const SMALLEST_STEP: TimeDelta = TimeDelta::milliseconds(1);

#[must_use]
pub fn sign_newer_grant(
    approver: &DeviceIdentity,
    device: &Device,
    now: DateTime<Utc>,
) -> DeviceGrant {
    let granted_at = match &device.grant {
        Some(earlier) => now.max(find_next_moment(earlier.granted_at)),
        None => now,
    };
    sign_device_grant(approver, &GrantedDevice::from(device), granted_at)
}

fn find_next_moment(moment: DateTime<Utc>) -> DateTime<Utc> {
    moment
        .checked_add_signed(SMALLEST_STEP)
        .unwrap_or(DateTime::<Utc>::MAX_UTC)
}
