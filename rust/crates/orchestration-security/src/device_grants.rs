use chrono::{DateTime, Utc};
use orchestration_core::device::{DeviceKind, DeviceRole, HardwareKeyKind};
use orchestration_core::device_grant::{DeviceGrant, GrantedDevice};

use crate::canonical_message::{encode_canonical_message, encode_timestamp};
use crate::error::SecurityError;
use crate::identity::{DeviceIdentity, verify_signature};

const GRANT_DOMAIN: &str = "agents-orchestration/device-grant/1";

#[must_use]
pub fn sign_device_grant(
    approver: &DeviceIdentity,
    device: &GrantedDevice<'_>,
    granted_at: DateTime<Utc>,
) -> DeviceGrant {
    let approver_key = approver.public_identity().signing_public_key;
    let message = encode_grant(&approver_key, device, granted_at);
    DeviceGrant {
        signature: approver.sign(&message),
        approver_signing_public_key: approver_key,
        granted_at,
    }
}

pub fn verify_device_grant(
    grant: &DeviceGrant,
    device: &GrantedDevice<'_>,
) -> Result<(), SecurityError> {
    let approver_key = &grant.approver_signing_public_key;
    let message = encode_grant(approver_key, device, grant.granted_at);
    verify_signature(approver_key, &message, &grant.signature)
}

fn encode_grant(
    approver_key: &[u8],
    device: &GrantedDevice<'_>,
    granted_at: DateTime<Utc>,
) -> Vec<u8> {
    encode_canonical_message(
        GRANT_DOMAIN,
        &[
            approver_key,
            device.signing_public_key,
            device.sealing_public_key,
            device.name.as_bytes(),
            write_role(device.role),
            write_kind(device.kind),
            write_key_kind(device.key_kind),
            &encode_timestamp(granted_at),
        ],
    )
}

fn write_role(role: DeviceRole) -> &'static [u8] {
    match role {
        DeviceRole::Client => b"client",
        DeviceRole::Runner => b"runner",
        DeviceRole::ClientAndRunner => b"client-and-runner",
    }
}

fn write_kind(kind: DeviceKind) -> &'static [u8] {
    match kind {
        DeviceKind::Computer => b"computer",
        DeviceKind::Phone => b"phone",
    }
}

fn write_key_kind(key_kind: HardwareKeyKind) -> &'static [u8] {
    match key_kind {
        HardwareKeyKind::SecureEnclave => b"secure-enclave",
        HardwareKeyKind::Tpm => b"tpm",
        HardwareKeyKind::StrongBox => b"strong-box",
        HardwareKeyKind::Software => b"software",
    }
}
