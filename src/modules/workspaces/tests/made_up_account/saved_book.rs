use std::collections::{BTreeMap, BTreeSet};

use agon_modules::workspaces::{SealedWorkspaceKey, Workspace, WorkspaceBook};
use agon_shared::ids::{DeviceId, WorkspaceId};
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct SavedBook {
    pub workspaces: BTreeMap<WorkspaceId, Workspace>,
    pub workspace_keys: BTreeMap<DeviceId, Vec<SealedWorkspaceKey>>,
    pub workspaces_needing_new_key: BTreeSet<WorkspaceId>,
    pub unread_new_keys: BTreeSet<DeviceId>,
    pub key_revisions: BTreeMap<DeviceId, u64>,
}

impl SavedBook {
    pub fn replace_key(
        &mut self,
        device_id: &DeviceId,
        sealed_key: SealedWorkspaceKey,
    ) {
        self.drop_key(device_id, sealed_key.workspace_id);
        let keys = self.workspace_keys.entry(device_id.clone()).or_default();
        keys.push(sealed_key);
    }

    pub fn drop_key(
        &mut self,
        device_id: &DeviceId,
        workspace_id: WorkspaceId,
    ) {
        if let Some(keys) = self.workspace_keys.get_mut(device_id) {
            keys.retain(|key| key.workspace_id != workspace_id);
        }
    }
}

pub fn rewrite_book(
    book: &mut WorkspaceBook,
    change: impl FnOnce(&mut SavedBook),
) {
    let written = serde_json::to_vec(book).expect("the book is written");
    let mut saved: SavedBook =
        serde_json::from_slice(&written).expect("the written book is known");
    change(&mut saved);
    let changed = serde_json::to_vec(&saved).expect("the change is written");
    *book = serde_json::from_slice(&changed).expect("the book is read");
}
