use orchestration_core::identifiers::DeviceId;
use serde::Deserialize;
use serde_json::Value;

use crate::command_reply::encode_reply;
use crate::node::Node;
use crate::node_error::NodeError;
use crate::views::describe_fresh_app_servers;

pub(super) const BACKUP_REQUEST_COMMAND_NAMES: [&str; 2] =
    ["request_server_backup", "withdraw_server_backup"];

#[derive(Debug, Deserialize)]
#[serde(tag = "command", rename_all = "snake_case", deny_unknown_fields)]
pub(super) enum BackupRequestCommand {
    RequestServerBackup { device_id: DeviceId },
    WithdrawServerBackup { device_id: DeviceId },
}

pub(super) async fn handle_backup_request_command(
    node: &Node,
    command: BackupRequestCommand,
) -> Result<Value, NodeError> {
    let session = node.open_session()?;
    let client = session.client();
    let fresh_view = match command {
        BackupRequestCommand::RequestServerBackup { device_id } => {
            client.request_server_backup(&device_id).await?
        }
        BackupRequestCommand::WithdrawServerBackup { device_id } => {
            client.withdraw_server_backup(&device_id).await?
        }
    };
    let own_device = &session.account.device;
    let view = describe_fresh_app_servers(&fresh_view, Some(own_device));
    encode_reply(&view)
}
