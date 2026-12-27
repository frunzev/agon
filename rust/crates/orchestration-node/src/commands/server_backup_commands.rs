use serde::Deserialize;
use serde_json::Value;

#[cfg(feature = "app-server")]
use crate::app_server_hosting::{
    start_server_backup, stop_server_backup, take_over_app_server,
};
#[cfg(feature = "app-server")]
use crate::command_reply::encode_reply;
use crate::node::Node;
use crate::node_error::NodeError;
#[cfg(feature = "app-server")]
use crate::views::describe_fresh_app_servers;

pub(super) const SERVER_BACKUP_COMMAND_NAMES: [&str; 3] = [
    "start_server_backup",
    "stop_server_backup",
    "take_over_app_server",
];

#[derive(Debug, Deserialize)]
#[serde(tag = "command", rename_all = "snake_case", deny_unknown_fields)]
pub(super) enum ServerBackupCommand {
    StartServerBackup {},
    StopServerBackup {},
    TakeOverAppServer {},
}

#[cfg(feature = "app-server")]
pub(super) async fn handle_server_backup_command(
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

#[cfg(not(feature = "app-server"))]
pub(super) fn handle_server_backup_command(
    _node: &Node,
    _command: ServerBackupCommand,
) -> std::future::Ready<Result<Value, NodeError>> {
    std::future::ready(Err(NodeError::HostingUnavailable))
}
