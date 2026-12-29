use std::collections::BTreeSet;

use chrono::{DateTime, Utc};
use orchestration_core::identifiers::{AttachedFileId, DeviceId, WorkspaceId};
use orchestration_core::server_group::{
    ServerGroup, ServerMember, ServerStanding,
};
use serde::{Deserialize, Serialize};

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
