use agon_modules::workspaces::{Workspace, list_workspaces};
use agon_shared::ids::{DeviceId, WorkspaceId};
use agon_shared::policies::ApprovalPolicy;
use orchestration_api::catalog::ChangeWorkspaceApprovalPolicyRequest;
use orchestration_core::device::{Device, DeviceRole};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::device_departures::revoke_device;
use super::device_role_change::change_device_role;
use crate::command_reply::encode_reply;
use crate::content_sealing::open_audit;
use crate::node::{DeviceSession, Node};
use crate::node_error::NodeError;
use crate::peer_trust::trusted_peer_address;

pub(super) const DEVICE_COMMAND_NAMES: [&str; 5] = [
    "list_devices",
    "revoke_device",
    "change_device_role",
    "change_workspace_approval_policy",
    "list_audit",
];

#[derive(Debug, Deserialize)]
#[serde(tag = "command", rename_all = "snake_case", deny_unknown_fields)]
pub(super) enum DeviceCommand {
    ListDevices {},
    RevokeDevice {
        device_id: DeviceId,
    },
    ChangeDeviceRole {
        device_id: DeviceId,
        role: DeviceRole,
    },
    ChangeWorkspaceApprovalPolicy {
        workspace_id: WorkspaceId,
        approval_policy: ApprovalPolicy,
    },
    ListAudit {},
}

#[derive(Debug, Serialize)]
struct DeviceView {
    device: Device,
    is_this_device: bool,
    workspace_names: Vec<String>,
    peer_address_verified: bool,
}

pub(super) async fn handle_device_command(
    node: &Node,
    command: DeviceCommand,
) -> Result<Value, NodeError> {
    let session = node.open_session()?;
    let client = session.client();
    match command {
        DeviceCommand::ListDevices {} => {
            let devices = session.list_devices().await?;
            let workspaces = list_workspaces(&session).await?;
            encode_reply(&build_device_views(&session, &devices, &workspaces))
        }
        DeviceCommand::RevokeDevice { device_id } => {
            revoke_device(node, &session, &device_id).await?;
            Ok(Value::Null)
        }
        DeviceCommand::ChangeDeviceRole { device_id, role } => {
            change_device_role(node, &session, &device_id, role).await?;
            Ok(Value::Null)
        }
        DeviceCommand::ChangeWorkspaceApprovalPolicy {
            workspace_id,
            approval_policy,
        } => {
            let request =
                ChangeWorkspaceApprovalPolicyRequest { approval_policy };
            let workspace = client
                .change_workspace_approval_policy(workspace_id, &request)
                .await?;
            encode_reply(&workspace)
        }
        DeviceCommand::ListAudit {} => {
            let audit = client.read_audit().await?;
            encode_reply(&open_audit(&session.keyring, audit))
        }
    }
}

pub(super) fn find_device<'devices>(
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

fn build_device_views(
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
