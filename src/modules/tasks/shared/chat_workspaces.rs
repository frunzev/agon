use std::collections::BTreeSet;

use agon_shared::ids::{DeviceId, WorkspaceId};

use crate::devices::Device;

#[must_use]
pub fn list_chat_workspaces<'devices>(
    account_devices: impl IntoIterator<Item = &'devices Device>,
    starter_id: &DeviceId,
) -> BTreeSet<WorkspaceId> {
    let mut account_workspaces = BTreeSet::new();
    for device in account_devices {
        let is_paired_starter = device.id == *starter_id && !device.revoked;
        if is_paired_starter && !device.workspaces.is_empty() {
            return device.workspaces.iter().copied().collect();
        }
        account_workspaces.extend(&device.workspaces);
    }
    account_workspaces
}
