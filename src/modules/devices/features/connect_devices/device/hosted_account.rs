use serde::Deserialize;
use serde_json::Value;

use super::account_commands::{
    AccountSetup, create_account, ensure_new_account,
};
use crate::devices::keep_server_group;
use crate::devices::shared::{
    DeviceRole, Node, NodeError, encode_reply, forget_hosted_app_server,
    host_app_server,
};

#[derive(Debug, Deserialize)]
#[serde(tag = "command", rename_all = "snake_case", deny_unknown_fields)]
pub enum HostedAccountCommand {
    CreateHostedAccount {
        workspace_name: String,
        device_name: String,
        role: DeviceRole,
    },
}

pub async fn create_hosted_account(
    node: &Node,
    command: HostedAccountCommand,
) -> Result<Value, NodeError> {
    let HostedAccountCommand::CreateHostedAccount {
        workspace_name,
        device_name,
        role,
    } = command;

    ensure_new_account(node, &device_name, &workspace_name)?;
    if role == DeviceRole::Runner {
        return Err(NodeError::HostingNeedsClient);
    }
    let access = host_app_server(node).await?;
    let setup_code =
        access.setup_code.ok_or(NodeError::HostedServerHasAccount)?;
    let account_setup = AccountSetup {
        server_address: access.local_address,
        setup_code,
        device_name,
        role,
        workspace_name,
    };
    let created = create_account(node, account_setup).await;
    if created.is_err() && node.device_files().load_account()?.is_none() {
        forget_hosted_app_server(node).await?;
    }
    let summary = created?;
    keep_server_group(node)?;
    encode_reply(&summary)
}
