use serde::Deserialize;
use serde_json::Value;

use crate::command_reply::encode_reply;
use crate::device_files::ComputerPermission;
use crate::node::Node;
use crate::node_error::NodeError;

pub(super) const COMPUTER_PERMISSION_COMMAND_NAMES: [&str; 2] =
    ["computer_permission", "choose_computer_permission"];

#[derive(Debug, Deserialize)]
#[serde(tag = "command", rename_all = "snake_case", deny_unknown_fields)]
pub(super) enum ComputerPermissionCommand {
    ComputerPermission {
        permission: ComputerPermission,
    },
    ChooseComputerPermission {
        permission: ComputerPermission,
        allowed: bool,
    },
}

pub(super) fn handle_permission_command(
    node: &Node,
    command: &ComputerPermissionCommand,
) -> Result<Value, NodeError> {
    match *command {
        ComputerPermissionCommand::ComputerPermission { permission } => {
            encode_reply(&node.device_files().allows(permission)?)
        }
        ComputerPermissionCommand::ChooseComputerPermission {
            permission,
            allowed,
        } => {
            node.device_files().choose_permission(permission, allowed)?;
            Ok(Value::Null)
        }
    }
}
