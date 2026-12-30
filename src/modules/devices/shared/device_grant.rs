use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use super::device_record::{Device, DeviceKind, DeviceRole, HardwareKeyKind};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeviceGrant {
    pub approver_signing_public_key: Vec<u8>,
    pub granted_at: DateTime<Utc>,
    pub signature: Vec<u8>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GrantedDevice<'device> {
    pub name: &'device str,
    pub role: DeviceRole,
    pub kind: DeviceKind,
    pub key_kind: HardwareKeyKind,
    pub signing_public_key: &'device [u8],
    pub sealing_public_key: &'device [u8],
}

impl<'device> From<&'device Device> for GrantedDevice<'device> {
    fn from(device: &'device Device) -> Self {
        Self {
            name: &device.name,
            role: device.role,
            kind: device.kind,
            key_kind: device.key_kind,
            signing_public_key: &device.signing_public_key,
            sealing_public_key: &device.sealing_public_key,
        }
    }
}
