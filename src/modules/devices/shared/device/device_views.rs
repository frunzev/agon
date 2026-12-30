use agon_shared::ids::DeviceId;
use serde::Serialize;

use super::node_error::NodeError;
use crate::devices::shared::{Device, DeviceSession, trusted_peer_address};
use crate::workspaces::Workspace;

#[derive(Debug, Serialize)]
pub struct DeviceView {
    device: Device,
    is_this_device: bool,
    workspace_names: Vec<String>,
    peer_address_verified: bool,
}

pub fn find_device<'devices>(
    devices: &'devices [Device],
    device_id: &DeviceId,
) -> Result<&'devices Device, NodeError> {
    devices
        .iter()
        .find(|device| &device.id == device_id)
        .ok_or_else(|| NodeError::NotFound {
            kind: "device",
            identifier: device_id.0.clone(),
        })
}

pub fn build_device_views(
    session: &DeviceSession,
    devices: &[Device],
    workspaces: &[Workspace],
) -> Vec<DeviceView> {
    let this_device_id = session.identity.device_id();
    let mut device_views = Vec::new();
    for device in devices {
        let mut workspace_names = Vec::new();
        for workspace in workspaces {
            if device.workspaces.contains(&workspace.id) {
                workspace_names.push(workspace.name.clone());
            }
        }
        device_views.push(DeviceView {
            device: device.clone(),
            is_this_device: device.id == this_device_id,
            workspace_names,
            peer_address_verified: trusted_peer_address(device).is_ok(),
        });
    }
    device_views
}
