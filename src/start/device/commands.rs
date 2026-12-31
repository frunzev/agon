mod command_areas;

#[cfg(feature = "runner")]
use agon_modules::agents::handle_agent_login_command;
use agon_modules::agents::{
    handle_agent_catalog_command, handle_agent_place_command,
    handle_agon_chat_command, handle_rule_command, handle_skill_command,
};
#[cfg(feature = "app-server")]
use agon_modules::devices::create_hosted_account;
use agon_modules::devices::{
    Node, NodeError, handle_account_command, handle_backup_request_command,
    handle_device_command, handle_network_reach_command,
    handle_pairing_command, handle_permission_command,
    handle_server_backup_command, render_reply,
};
use agon_modules::projects::{
    handle_file_command, handle_project_command,
    handle_protected_files_command, handle_requirement_review_command,
};
use agon_modules::tasks::{
    handle_approval_command, handle_attached_file_command,
    handle_confirm_command, handle_live_command, handle_run_command,
    handle_runner_command, handle_task_command, handle_terminal_command,
};
use agon_modules::workflows::{
    handle_sign_workflow_command, handle_workflow_command,
};
use agon_modules::workspaces::{
    DeviceProblem, answer_choose_devices_command,
    answer_create_workspace_command,
};
use serde::de::DeserializeOwned;
use serde_json::Value;

use crate::commands::command_areas::{
    CapabilityArea, CommandArea, MembershipArea, find_command_area,
};

pub use crate::commands::command_areas::command_names;

const COMMAND_FIELD: &str = "command";

pub async fn dispatch_command(node: &Node, command_json: &str) -> String {
    let outcome = run_command(node, command_json).await;
    render_reply(&outcome)
}

async fn run_command(
    node: &Node,
    command_json: &str,
) -> Result<Value, NodeError> {
    let command: Value = serde_json::from_str(command_json)
        .map_err(|error| NodeError::InvalidCommand(error.to_string()))?;
    let name = read_command_name(&command)?;
    let area = find_command_area(&name)?;
    node.settle_server_group().await;
    let run = || run_area_command(node, area, &name, command.clone());
    match run().await.map_err(DeviceProblem::from) {
        Err(problem) if problem.needs_current_keys() => {
            node.renew_account().await?;
            run().await
        }
        outcome => Ok(outcome?),
    }
}

async fn run_area_command(
    node: &Node,
    area: CommandArea,
    name: &str,
    command: Value,
) -> Result<Value, NodeError> {
    match area {
        CommandArea::Account => {
            handle_account_command(node, parse_command(name, command)?).await
        }
        CommandArea::Capability(capability) => {
            run_capability_command(node, capability, name, command).await
        }
        CommandArea::NetworkReach => {
            handle_network_reach_command(node, &parse_command(name, command)?)
        }
        CommandArea::ComputerPermission => {
            handle_permission_command(node, &parse_command(name, command)?)
        }
        CommandArea::Pairing => {
            handle_pairing_command(node, parse_command(name, command)?).await
        }
        CommandArea::Membership(membership) => {
            run_membership_command(node, membership, name, command).await
        }
        CommandArea::Project => {
            handle_project_command(node, parse_command(name, command)?).await
        }
        CommandArea::Skill => {
            handle_skill_command(node, parse_command(name, command)?).await
        }
        CommandArea::Rule => {
            handle_rule_command(node, parse_command(name, command)?).await
        }
        CommandArea::Workflow => {
            handle_workflow_command(node, parse_command(name, command)?).await
        }
        CommandArea::WorkflowSignature => {
            let parsed = parse_command(name, command)?;
            handle_sign_workflow_command(node, parsed).await
        }
        CommandArea::AgonChat => {
            handle_agon_chat_command(node, parse_command(name, command)?).await
        }
        CommandArea::AgentCatalog => {
            handle_agent_catalog_command(&parse_command(name, command)?)
        }
        CommandArea::Task => {
            handle_task_command(node, parse_command(name, command)?).await
        }
        CommandArea::Run => {
            handle_run_command(node, parse_command(name, command)?).await
        }
        CommandArea::Live => {
            handle_live_command(node, parse_command(name, command)?).await
        }
        CommandArea::Terminal => {
            handle_terminal_command(node, parse_command(name, command)?).await
        }
        CommandArea::File => {
            handle_file_command(node, parse_command(name, command)?).await
        }
        CommandArea::Approval => {
            handle_approval_command(node, parse_command(name, command)?).await
        }
        CommandArea::Confirm => {
            handle_confirm_command(node, parse_command(name, command)?).await
        }
        CommandArea::Runner => {
            handle_runner_command(node, parse_command(name, command)?).await
        }
        CommandArea::AgentPlace => {
            let parsed = parse_command(name, command)?;
            handle_agent_place_command(node, &parsed).await
        }
        CommandArea::ProtectedFiles => {
            let parsed = parse_command(name, command)?;
            handle_protected_files_command(node, parsed).await
        }
        CommandArea::RequirementReview => {
            let parsed = parse_command(name, command)?;
            handle_requirement_review_command(node, parsed).await
        }
        CommandArea::BackupRequest => {
            let parsed = parse_command(name, command)?;
            handle_backup_request_command(node, parsed).await
        }
        CommandArea::AttachedFile => {
            let parsed = parse_command(name, command)?;
            handle_attached_file_command(node, parsed).await
        }
    }
}

async fn run_membership_command(
    node: &Node,
    membership: MembershipArea,
    name: &str,
    command: Value,
) -> Result<Value, NodeError> {
    match membership {
        MembershipArea::Device => {
            handle_device_command(node, parse_command(name, command)?).await
        }
        MembershipArea::CreateWorkspace => {
            let parsed = parse_command(name, command)?;
            Ok(answer_create_workspace_command(node, parsed).await?)
        }
        MembershipArea::ChooseDevices => {
            let parsed = parse_command(name, command)?;
            Ok(answer_choose_devices_command(node, parsed).await?)
        }
    }
}

async fn run_capability_command(
    node: &Node,
    capability: CapabilityArea,
    name: &str,
    command: Value,
) -> Result<Value, NodeError> {
    match capability {
        #[cfg(feature = "app-server")]
        CapabilityArea::HostedAccount => {
            create_hosted_account(node, parse_command(name, command)?).await
        }
        #[cfg(not(feature = "app-server"))]
        CapabilityArea::HostedAccount => Err(NodeError::HostingUnavailable),
        #[cfg(feature = "runner")]
        CapabilityArea::AgentLogin => {
            let parsed = parse_command(name, command)?;
            handle_agent_login_command(node, parsed).await
        }
        #[cfg(not(feature = "runner"))]
        CapabilityArea::AgentLogin => Err(NodeError::RunnerUnavailable),
        CapabilityArea::ServerBackup => {
            let parsed = parse_command(name, command)?;
            handle_server_backup_command(node, parsed).await
        }
    }
}

fn read_command_name(command: &Value) -> Result<String, NodeError> {
    let name = command.get(COMMAND_FIELD).and_then(Value::as_str);
    let Some(name) = name else {
        return Err(NodeError::InvalidCommand(format!(
            "the {COMMAND_FIELD} field is missing or not text"
        )));
    };
    Ok(name.to_owned())
}

fn parse_command<Command: DeserializeOwned>(
    name: &str,
    command: Value,
) -> Result<Command, NodeError> {
    serde_json::from_value(command).map_err(|error| {
        NodeError::InvalidArguments {
            command: name.to_owned(),
            problem: error.to_string(),
        }
    })
}
