use serde::Deserialize;
use serde_json::Value;

#[cfg(feature = "server")]
use super::app_servers::describe_fresh_app_servers;
#[cfg(feature = "server")]
use super::copy_use::take_over_app_server;
#[cfg(feature = "server")]
use super::server_backup::{start_server_backup, stop_server_backup};
#[cfg(feature = "server")]
use crate::devices::shared::encode_reply;
use crate::devices::shared::{Node, NodeError};

pub const SERVER_BACKUP_COMMAND_NAMES: [&str; 3] = [
    "start_server_backup",
    "stop_server_backup",
    "take_over_app_server",
];

#[derive(Debug, Deserialize)]
#[serde(tag = "command", rename_all = "snake_case", deny_unknown_fields)]
pub enum ServerBackupCommand {
    StartServerBackup {},
    StopServerBackup {},
    TakeOverAppServer {},
}

#[cfg(feature = "server")]
pub async fn handle_server_backup_command(
    node: &Node,
    command: ServerBackupCommand,
) -> Result<Value, NodeError> {
    match command {
        ServerBackupCommand::StartServerBackup {} => {
            start_server_backup(node).await?;
        }
        ServerBackupCommand::StopServerBackup {} => {
            stop_server_backup(node).await?;
        }
        ServerBackupCommand::TakeOverAppServer {} => {
            take_over_app_server(node).await?;
        }
    }
    let session = node.open_session()?;
    let fresh_view = node.refresh_server_group(&session).await?;
    let own_device = &session.account.device;
    let view = describe_fresh_app_servers(&fresh_view, Some(own_device));
    encode_reply(&view)
}

#[cfg(not(feature = "server"))]
pub fn handle_server_backup_command(
    _node: &Node,
    _command: ServerBackupCommand,
) -> std::future::Ready<Result<Value, NodeError>> {
    std::future::ready(Err(NodeError::HostingUnavailable))
}
