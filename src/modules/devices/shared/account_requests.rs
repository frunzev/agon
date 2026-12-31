use std::collections::BTreeSet;

use agon_shared::encryption::encode_canonical_message;
use agon_shared::ids::{DeviceId, WorkspaceId};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::device_grant::{DeviceGrant, GrantedDevice};
use super::device_record::{Device, DeviceKind, DeviceRole, HardwareKeyKind};
use super::peer_address::SignedPeerAddress;
use crate::workspaces::{SealedWorkspaceKey, Workspace, WorkspaceProofs};

pub const PAIR_AGAIN_REFUSAL: &str =
    "the device must be paired with the account again";

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeviceRegistration {
    pub name: String,
    pub role: DeviceRole,
    #[serde(default)]
    pub kind: DeviceKind,
    pub key_kind: HardwareKeyKind,
    pub signing_public_key: Vec<u8>,
    pub sealing_public_key: Vec<u8>,
    #[serde(default)]
    pub machine_fingerprint: Option<String>,
    #[serde(default)]
    pub peer_address: Option<SignedPeerAddress>,
}

impl<'device> From<&'device DeviceRegistration> for GrantedDevice<'device> {
    fn from(registration: &'device DeviceRegistration) -> Self {
        Self {
            name: &registration.name,
            role: registration.role,
            kind: registration.kind,
            key_kind: registration.key_kind,
            signing_public_key: &registration.signing_public_key,
            sealing_public_key: &registration.sealing_public_key,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CreateAccountRequest {
    pub device: DeviceRegistration,
    pub grant: DeviceGrant,
    pub workspace_name: String,
    pub sealed_workspace_key: SealedWorkspaceKey,
    #[serde(default)]
    pub workspace_proofs: WorkspaceProofs,
    pub setup_code: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AccountView {
    pub device: Device,
    pub workspaces: Vec<Workspace>,
    pub sealed_workspace_keys: Vec<SealedWorkspaceKey>,
    #[serde(default)]
    pub workspaces_needing_new_key: Vec<WorkspaceId>,
    #[serde(default)]
    pub key_revision: u64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PairingSessionCreated {
    pub code: String,
    pub started_at: DateTime<Utc>,
    pub expires_at: DateTime<Utc>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct JoinRequest {
    pub code: String,
    pub device: DeviceRegistration,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct JoinAccepted {
    pub join_id: Uuid,
    pub approver_signing_public_key: Vec<u8>,
    pub approver_sealing_public_key: Vec<u8>,
    pub approver_commitment: Vec<u8>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PairingCommitment {
    pub commitment: Vec<u8>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PairingNonce {
    pub nonce: Vec<u8>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct JoiningDevice {
    pub name: String,
    pub role: DeviceRole,
    #[serde(default)]
    pub kind: DeviceKind,
    pub key_kind: HardwareKeyKind,
    pub signing_public_key: Vec<u8>,
    pub sealing_public_key: Vec<u8>,
    pub joiner_nonce: Option<Vec<u8>>,
    pub approver_nonce: Option<Vec<u8>>,
    #[serde(default)]
    pub replaces: Option<String>,
}

impl<'device> From<&'device JoiningDevice> for GrantedDevice<'device> {
    fn from(joining: &'device JoiningDevice) -> Self {
        Self {
            name: &joining.name,
            role: joining.role,
            kind: joining.kind,
            key_kind: joining.key_kind,
            signing_public_key: &joining.signing_public_key,
            sealing_public_key: &joining.sealing_public_key,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PairingRequestView {
    pub code: String,
    pub started_at: DateTime<Utc>,
    pub expires_at: DateTime<Utc>,
    pub joining: Option<JoiningDevice>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ApprovePairingRequest {
    pub grant: DeviceGrant,
    pub introduction: Vec<u8>,
    pub sealed_workspace_keys: Vec<SealedWorkspaceKey>,
    pub approval_signature: Vec<u8>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum JoinStatus {
    Waiting {
        approver_nonce: Option<Vec<u8>>,
    },
    Approved {
        account: Box<AccountView>,
        approver_nonce: Vec<u8>,
        introduction: Vec<u8>,
        approval_signature: Vec<u8>,
    },
    Rejected,
    Expired,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PublishPeerAddressRequest {
    pub address: SignedPeerAddress,
    #[serde(default)]
    pub machine_fingerprint: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChangeDeviceRoleRequest {
    pub role: DeviceRole,
    pub grant: DeviceGrant,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RevokeDeviceRequest {
    pub approval_signature: Vec<u8>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kept_devices: Option<BTreeSet<DeviceId>>,
}

const REVOCATION_STATEMENT_PREFIX: &str =
    "orchestration-device-revocation-v1:";
const KEEPING_REVOCATION_DOMAIN: &str = "orchestration-device-revocation-v2";

#[must_use]
pub fn revocation_statement(device_id: &DeviceId) -> Vec<u8> {
    format!("{REVOCATION_STATEMENT_PREFIX}{}", device_id.0).into_bytes()
}

#[must_use]
pub fn keeping_revocation_statement(
    device_id: &DeviceId,
    kept_devices: &BTreeSet<DeviceId>,
) -> Vec<u8> {
    let mut parts = vec![device_id.0.as_bytes()];
    for kept_id in kept_devices {
        parts.push(kept_id.0.as_bytes());
    }
    encode_canonical_message(KEEPING_REVOCATION_DOMAIN, &parts)
}
