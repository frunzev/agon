use orchestration_core::device::Device;
use orchestration_core::identifiers::DeviceId;
use orchestration_core::peer_address::ENDPOINT_PUBLIC_KEY_LENGTH;

use crate::device_roles::can_decide_approvals;
use crate::node_error::NodeError;
use crate::peer_trust::find_devices_with_peer_key;

pub fn check_terminal_peer(
    devices: &[Device],
    runner_id: &DeviceId,
    peer_key: &[u8; ENDPOINT_PUBLIC_KEY_LENGTH],
) -> Result<(), NodeError> {
    for client in find_devices_with_peer_key(devices, peer_key) {
        if check_terminal_client(devices, runner_id, &client.id).is_ok() {
            return Ok(());
        }
    }
    Err(NodeError::UntrustedTerminalClient)
}

pub fn check_terminal_client(
    devices: &[Device],
    runner_id: &DeviceId,
    client_id: &DeviceId,
) -> Result<(), NodeError> {
    let runner = find_trusted_device(devices, runner_id);
    let client = find_trusted_device(devices, client_id);
    let (Some(runner), Some(client)) = (runner, client) else {
        return Err(NodeError::UntrustedTerminalClient);
    };
    let shares_every_workspace = runner
        .workspaces
        .iter()
        .all(|workspace_id| client.workspaces.contains(workspace_id));
    let may_open = can_decide_approvals(client.role)
        && !runner.workspaces.is_empty()
        && shares_every_workspace;
    if !may_open {
        return Err(NodeError::UntrustedTerminalClient);
    }
    Ok(())
}

fn find_trusted_device<'devices>(
    devices: &'devices [Device],
    device_id: &DeviceId,
) -> Option<&'devices Device> {
    let mut trusted_devices = devices.iter().filter(|device| !device.revoked);
    trusted_devices.find(|device| &device.id == device_id)
}
