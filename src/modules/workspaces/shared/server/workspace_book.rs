use std::collections::{BTreeMap, BTreeSet};

use agon_shared::ids::{DeviceId, WorkspaceId};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::workspaces::shared::{SealedWorkspaceKey, Workspace};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct KeyChange {
    workspace_id: WorkspaceId,
    changed_at: DateTime<Utc>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorkspaceBook {
    workspaces: BTreeMap<WorkspaceId, Workspace>,
    workspace_keys: BTreeMap<DeviceId, Vec<SealedWorkspaceKey>>,
    #[serde(default)]
    workspaces_needing_new_key: BTreeSet<WorkspaceId>,
    #[serde(default)]
    unread_new_keys: BTreeSet<DeviceId>,
    #[serde(default)]
    key_changes: BTreeMap<DeviceId, Vec<KeyChange>>,
    #[serde(default)]
    key_revisions: BTreeMap<DeviceId, u64>,
}

impl WorkspaceBook {
    pub fn list(&self) -> impl Iterator<Item = &Workspace> {
        self.workspaces.values()
    }

    #[must_use]
    pub fn contains(&self, workspace_id: WorkspaceId) -> bool {
        self.workspaces.contains_key(&workspace_id)
    }

    #[must_use]
    pub fn find(&self, workspace_id: WorkspaceId) -> Option<&Workspace> {
        self.workspaces.get(&workspace_id)
    }

    pub(in crate::workspaces) fn find_mut(
        &mut self,
        workspace_id: WorkspaceId,
    ) -> Option<&mut Workspace> {
        self.workspaces.get_mut(&workspace_id)
    }

    pub(in crate::workspaces) fn add(&mut self, workspace: Workspace) {
        self.workspaces.insert(workspace.id, workspace);
    }

    pub(in crate::workspaces) fn remove(&mut self, workspace_id: WorkspaceId) {
        for sealed_keys in self.workspace_keys.values_mut() {
            sealed_keys.retain(|sealed| sealed.workspace_id != workspace_id);
        }
        self.workspaces.remove(&workspace_id);
        self.workspaces_needing_new_key.remove(&workspace_id);
        for changes in self.key_changes.values_mut() {
            changes.retain(|change| change.workspace_id != workspace_id);
        }
    }

    #[must_use]
    pub fn list_keys(&self, device_id: &DeviceId) -> &[SealedWorkspaceKey] {
        self.workspace_keys
            .get(device_id)
            .map_or(&[], Vec::as_slice)
    }

    #[must_use]
    pub fn find_key(
        &self,
        device_id: &DeviceId,
        workspace_id: WorkspaceId,
    ) -> Option<&SealedWorkspaceKey> {
        self.list_keys(device_id)
            .iter()
            .find(|stored| stored.workspace_id == workspace_id)
    }

    pub(in crate::workspaces) fn store_key(
        &mut self,
        device_id: &DeviceId,
        sealed_key: &SealedWorkspaceKey,
    ) {
        let sealed_keys =
            self.workspace_keys.entry(device_id.clone()).or_default();
        sealed_keys
            .retain(|kept| kept.workspace_id != sealed_key.workspace_id);
        sealed_keys.push(sealed_key.clone());
    }

    pub(in crate::workspaces) fn forget_key(
        &mut self,
        device_id: &DeviceId,
        workspace_id: WorkspaceId,
    ) {
        if let Some(sealed_keys) = self.workspace_keys.get_mut(device_id) {
            sealed_keys.retain(|sealed| sealed.workspace_id != workspace_id);
        }
    }

    pub fn forget_device(&mut self, device_id: &DeviceId) {
        self.workspace_keys.remove(device_id);
        self.unread_new_keys.remove(device_id);
        self.key_changes.remove(device_id);
        self.key_revisions.remove(device_id);
    }

    #[must_use]
    pub(in crate::workspaces) fn count_key_changes(
        &self,
        device_id: &DeviceId,
        workspace_id: WorkspaceId,
        since: DateTime<Utc>,
    ) -> usize {
        self.key_changes.get(device_id).map_or(0, |changes| {
            changes
                .iter()
                .filter(|change| change.workspace_id == workspace_id)
                .filter(|change| change.changed_at > since)
                .count()
        })
    }

    pub(in crate::workspaces) fn note_key_change(
        &mut self,
        device_id: &DeviceId,
        workspace_id: WorkspaceId,
        changed_at: DateTime<Utc>,
        kept_since: DateTime<Utc>,
    ) {
        let changes = self.key_changes.entry(device_id.clone()).or_default();
        changes.retain(|change| change.changed_at > kept_since);
        changes.push(KeyChange {
            workspace_id,
            changed_at,
        });
    }

    pub fn list_needing_new_key(
        &self,
    ) -> impl Iterator<Item = WorkspaceId> + '_ {
        self.workspaces_needing_new_key.iter().copied()
    }

    pub(in crate::workspaces) fn ask_for_new_key(
        &mut self,
        workspace_id: WorkspaceId,
    ) {
        if self.contains(workspace_id) {
            self.workspaces_needing_new_key.insert(workspace_id);
        }
    }

    pub(in crate::workspaces) fn stop_asking_for_key(
        &mut self,
        workspace_id: WorkspaceId,
    ) {
        self.workspaces_needing_new_key.remove(&workspace_id);
    }

    #[must_use]
    pub fn has_unread_key(&self, device_id: &DeviceId) -> bool {
        self.unread_new_keys.contains(device_id)
    }

    #[must_use]
    pub fn key_revision(&self, device_id: &DeviceId) -> u64 {
        let revision = self.key_revisions.get(device_id);
        revision.copied().unwrap_or_default()
    }

    pub(in crate::workspaces) fn mark_key_unread(
        &mut self,
        device_id: &DeviceId,
    ) {
        let revision =
            self.key_revisions.entry(device_id.clone()).or_default();
        *revision = revision.saturating_add(1);
        self.unread_new_keys.insert(device_id.clone());
    }

    pub fn mark_key_read(&mut self, device_id: &DeviceId) {
        self.unread_new_keys.remove(device_id);
    }
}
