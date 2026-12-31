use agon_shared::ids::DeviceId;
use serde::Deserialize;
use serde_json::Value;

#[cfg(feature = "server")]
use super::own_evidence::add_own_evidence;
use super::sealed_audit::open_audit;
use crate::devices::shared::{
    DeviceRole, Node, NodeError, build_device_views, encode_reply,
};
use crate::devices::{
    send_device_revocation as revoke_device, send_device_role,
};
use crate::workspaces::list_workspaces;

pub const DEVICE_COMMAND_NAMES: [&str; 4] = [
    "list_devices",
    "revoke_device",
    "change_device_role",
    "list_audit",
];

#[derive(Debug, Deserialize)]
#[serde(tag = "command", rename_all = "snake_case", deny_unknown_fields)]
pub enum DeviceCommand {
    ListDevices {},
    RevokeDevice {
        device_id: DeviceId,
    },
    ChangeDeviceRole {
        device_id: DeviceId,
        role: DeviceRole,
    },
    ListAudit {},
}

pub async fn handle_device_command(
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
            send_device_role(node, &session, &device_id, role).await?;
            Ok(Value::Null)
        }
        DeviceCommand::ListAudit {} => {
            let audit = client.read_audit().await?;
            #[cfg(feature = "server")]
            let audit = add_own_evidence(node, audit)?;
            encode_reply(&open_audit(&session.keyring, audit))
        }
    }
}
