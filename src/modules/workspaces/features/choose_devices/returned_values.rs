use std::collections::{BTreeMap, BTreeSet};

use agon_shared::ids::{DeviceId, WorkspaceId};
use serde::{Deserialize, Serialize};

use crate::workspaces::shared::SealedWorkspaceKey;

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct AccessMarks {
    pub(super) members: BTreeMap<WorkspaceId, BTreeSet<DeviceId>>,
    pub(super) key_numbers: BTreeMap<WorkspaceId, u64>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct HandedKey {
    pub holder_id: DeviceId,
    pub giver_id: DeviceId,
    pub sealed_key: SealedWorkspaceKey,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReturnedAccess {
    pub workspace_id: WorkspaceId,
    pub keys: Vec<HandedKey>,
    pub left_devices: BTreeSet<DeviceId>,
}
