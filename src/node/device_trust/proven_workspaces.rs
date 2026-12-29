use orchestration_core::device::Device;
use orchestration_core::identifiers::WorkspaceId;
use orchestration_security::workspace_memberships::verify_membership;

use crate::content_sealing::WorkspaceKeyring;

#[must_use]
pub fn keep_proven_workspaces(
    keyring: &WorkspaceKeyring,
    devices: Vec<Device>,
) -> Vec<Device> {
    let mut checked_devices = Vec::new();
    for device in devices {
        let mut proven_workspaces = Vec::new();
        for workspace_id in &device.workspaces {
            if is_proven_member(keyring, &device, *workspace_id) {
                proven_workspaces.push(*workspace_id);
            }
        }
        checked_devices.push(Device {
            workspaces: proven_workspaces,
            ..device
        });
    }
    checked_devices
}

#[must_use]
pub fn is_proven_member(
    keyring: &WorkspaceKeyring,
    device: &Device,
    workspace_id: WorkspaceId,
) -> bool {
    let Ok(workspace_key) = keyring.key_for(workspace_id) else {
        return false;
    };
    let proof = device.workspace_proofs.get(&workspace_id);
    proof.is_some_and(|proof| {
        verify_membership(workspace_key, workspace_id, &device.id, proof)
            .is_ok()
    })
}
