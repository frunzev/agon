use serde::Deserialize;
use serde_json::Value;

use super::computer_permissions::ComputerPermission;
use crate::devices::shared::{Node, NodeError, encode_reply};

pub const COMPUTER_PERMISSION_COMMAND_NAMES: [&str; 2] =
    ["computer_permission", "choose_computer_permission"];

#[derive(Debug, Deserialize)]
#[serde(tag = "command", rename_all = "snake_case", deny_unknown_fields)]
pub enum ComputerPermissionCommand {
    ComputerPermission {
        permission: ComputerPermission,
    },
    ChooseComputerPermission {
        permission: ComputerPermission,
        allowed: bool,
    },
}

pub fn handle_permission_command(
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
