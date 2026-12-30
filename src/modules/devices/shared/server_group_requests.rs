use std::collections::BTreeSet;

use agon_shared::ids::{AttachedFileId, DeviceId, WorkspaceId};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use super::server_group::{ServerGroup, ServerMember, ServerStanding};
use super::signed_revocation::SignedRevocation;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReplicaCopy {
    pub device_id: DeviceId,
    pub verified_revision: u64,
    pub verified_at: DateTime<Utc>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ServerGroupView {
    pub group: ServerGroup,
    pub standing: ServerStanding,
    pub revision: u64,
    #[serde(default)]
    pub copies: Vec<ReplicaCopy>,
    #[serde(default)]
    pub offline_devices: BTreeSet<DeviceId>,
    #[serde(default)]
    pub requested_backups: BTreeSet<DeviceId>,
    #[serde(default)]
    pub revocations: Vec<SignedRevocation>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct JoinServerGroupRequest {
    pub member: ServerMember,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReplicaQuery {
    pub after: u64,
}

#[derive(
    Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize,
)]
pub struct StoredFile {
    pub workspace_id: WorkspaceId,
    pub file_id: AttachedFileId,
    pub size: u64,
}
