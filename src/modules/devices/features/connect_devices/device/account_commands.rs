use agon_shared::changes::ChangeTopic;
use agon_shared::ids::{WorkspaceId, generate_uuid};
use agon_shared::names::validate_name;
use chrono::Utc;
use serde::Deserialize;
use serde_json::Value;

use super::account_status::{
    check_server, describe_status, refresh_group_and_backup,
};
use crate::devices::shared::{
    AccountSummary, CreateAccountRequest, DeviceRole, GrantedDevice, Node,
    NodeError, ServerAddress, TrustRecord, encode_reply, sign_device_grant,
    summarize_account,
};
use crate::devices::{forget_this_device, register_this_device};
use crate::workspaces::{hand_over_new_key, sign_first_settings};

const GROUP_CHANGE_TOPICS: [ChangeTopic; 2] =
    [ChangeTopic::ServerGroup, ChangeTopic::Devices];

pub const ACCOUNT_COMMAND_NAMES: [&str; 5] = [
    "status",
    "create_account",
    "retry_server",
    "poll_events",
    "forget_this_device",
];

pub const HOSTED_ACCOUNT_COMMAND_NAMES: [&str; 1] = ["create_hosted_account"];

#[derive(Debug, Deserialize)]
#[serde(tag = "command", rename_all = "snake_case", deny_unknown_fields)]
pub enum AccountCommand {
    Status {},
    CreateAccount {
        server_address: String,
        setup_code: String,
        device_name: String,
        role: DeviceRole,
        workspace_name: String,
    },
    RetryServer {},
    PollEvents {
        after: u64,
    },
    ForgetThisDevice {},
}

#[derive(Debug)]
pub(super) struct AccountSetup {
    pub(super) server_address: String,
    pub(super) setup_code: String,
    pub(super) device_name: String,
    pub(super) role: DeviceRole,
    pub(super) workspace_name: String,
}

pub async fn handle_account_command(
    node: &Node,
    command: AccountCommand,
) -> Result<Value, NodeError> {
    match command {
        AccountCommand::Status {} => {
            encode_reply(&describe_status(node).await?)
        }
        AccountCommand::CreateAccount {
            server_address,
            setup_code,
            device_name,
            role,
            workspace_name,
        } => {
            let setup = AccountSetup {
                server_address,
                setup_code,
                device_name,
                role,
                workspace_name,
            };
            encode_reply(&create_account(node, setup).await?)
        }
        AccountCommand::RetryServer {} => {
            encode_reply(&check_server(node).await)
        }
        AccountCommand::PollEvents { after } => {
            let session = node.open_session()?;
            let events = session.client().poll_events(after).await?;
            let has_group_change =
                events.notifications.iter().any(|notification| {
                    GROUP_CHANGE_TOPICS.contains(&notification.topic)
                });
            if has_group_change {
                node.refresh_saved_account(&session).await?;
                refresh_group_and_backup(node, &session).await?;
            }
            encode_reply(&events)
        }
        AccountCommand::ForgetThisDevice {} => {
            forget_this_device(node).await?;
            Ok(Value::Null)
        }
    }
}

pub(super) fn ensure_new_account(
    node: &Node,
    device_name: &str,
    workspace_name: &str,
) -> Result<(), NodeError> {
    validate_name(device_name)?;
    validate_name(workspace_name)?;
    if node.device_files().load_account()?.is_some() {
        return Err(NodeError::AccountExists);
    }
    node.refuse_plain_file_key()
}

pub(super) async fn create_account(
    node: &Node,
    setup: AccountSetup,
) -> Result<AccountSummary, NodeError> {
    if setup.setup_code.trim().is_empty() {
        return Err(NodeError::EmptyText {
            field: "setup code",
        });
    }
    if setup.role == DeviceRole::Runner {
        return Err(NodeError::AccountNeedsClient);
    }
    ensure_new_account(node, &setup.device_name, &setup.workspace_name)?;
    let server_address = ServerAddress::parse(&setup.server_address)?;
    let server = node.connect_to_server(&server_address)?;

    let identity = node.prepare_pairing_identity()?;
    let device =
        register_this_device(node, &identity, setup.device_name, setup.role);
    let workspace_id = WorkspaceId(generate_uuid());
    let sealed_workspace_key = hand_over_new_key(&identity, workspace_id)?;
    let request = CreateAccountRequest {
        grant: sign_device_grant(
            &identity,
            &GrantedDevice::from(&device),
            Utc::now(),
        ),
        device,
        workspace_name: setup.workspace_name,
        sealed_workspace_key,
        workspace_proofs: sign_first_settings(
            &identity,
            workspace_id,
            Utc::now(),
        )?,
        setup_code: setup.setup_code,
    };

    let answered = server.signed(&identity).create_account(&request).await?;
    let record = TrustRecord::begin_with(&answered.device)?;
    let account = node.begin_account(&identity, &record, answered).await?;
    node.remember_app_server(&server)?;
    node.device_files().remove_pending_join()?;
    Ok(summarize_account(&account))
}
