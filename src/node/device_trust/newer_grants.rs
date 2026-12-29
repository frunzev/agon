use chrono::{DateTime, TimeDelta, Utc};
use orchestration_core::device::Device;
use orchestration_core::device_grant::{DeviceGrant, GrantedDevice};
use orchestration_security::device_grants::sign_device_grant;
use orchestration_security::identity::DeviceIdentity;

const SMALLEST_STEP: TimeDelta = TimeDelta::milliseconds(1);

#[must_use]
pub fn sign_newer_grant(
    approver: &DeviceIdentity,
    device: &Device,
    now: DateTime<Utc>,
) -> DeviceGrant {
    let granted_at = match &device.grant {
        Some(earlier) => now.max(earlier.granted_at + SMALLEST_STEP),
        None => now,
    };
    sign_device_grant(approver, &GrantedDevice::from(device), granted_at)
}
