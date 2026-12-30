use std::collections::BTreeMap;

use agon_shared::ids::{DeviceId, WorkspaceId};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use super::device_grant::DeviceGrant;
use super::peer_address::SignedPeerAddress;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DeviceRole {
    Client,
    Runner,
    ClientAndRunner,
}

#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize,
)]
#[serde(rename_all = "snake_case")]
pub enum DeviceKind {
    #[default]
    Computer,
    Phone,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HardwareKeyKind {
    SecureEnclave,
    Tpm,
    StrongBox,
    Software,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Device {
    pub id: DeviceId,
    pub name: String,
    pub role: DeviceRole,
    #[serde(default)]
    pub kind: DeviceKind,
    pub key_kind: HardwareKeyKind,
    pub signing_public_key: Vec<u8>,
    pub sealing_public_key: Vec<u8>,
    pub workspaces: Vec<WorkspaceId>,
    #[serde(default)]
    pub workspace_proofs: BTreeMap<WorkspaceId, Vec<u8>>,
    pub paired_at: DateTime<Utc>,
    pub approved_by: Option<DeviceId>,
    #[serde(default)]
    pub grant: Option<DeviceGrant>,
    pub last_seen: DateTime<Utc>,
    pub revoked: bool,
    pub peer_address: Option<SignedPeerAddress>,
    #[serde(default)]
    pub machine_fingerprint: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RunnerLink {
    #[serde(alias = "direct")]
    LocalNetwork,
    #[serde(alias = "relay")]
    OtherNetwork,
    Unreachable,
}
