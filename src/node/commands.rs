mod account_commands;
mod account_status;
mod agent_catalog_commands;
#[cfg(feature = "runner")]
mod agent_login_commands;
#[cfg(feature = "runner")]
mod agent_login_status;
mod agent_place_commands;
mod agon_chat_commands;
mod agon_prompt;
mod approval_commands;
mod approval_logging;
mod attached_file_commands;
mod backup_request_commands;
mod code_joining;
mod command_areas;
mod computer_permission_commands;
mod deletion_commands;
mod device_commands;
mod device_departures;
mod device_forgetting;
mod device_registration;
mod device_role_change;
mod file_commands;
mod file_holders;
mod folder_git_start;
#[cfg(feature = "app-server")]
mod hosted_account;
mod join_status;
mod join_words;
mod library_commands;
mod library_edits;
mod live_commands;
pub(crate) mod local_folder_checks;
mod local_folder_creation;
mod network_reach_commands;
mod pairing_approval;
mod pairing_commands;
mod person_answers;
mod project_commands;
mod project_saving;
mod protected_files_commands;
mod repository_sources;
mod requirement_review_commands;
mod run_commands;
mod runner_commands;
mod server_backup_commands;
mod server_visit;
mod shown_words;
mod skill_change_view;
mod skill_logging;
mod task_commands;
mod task_views;
mod terminal_commands;
mod workflow_commands;
mod workflow_logging;
mod workflow_skill_removal;
mod workflow_view;

use agon_modules::workspaces::{
    DeviceProblem, answer_choose_devices_command,
    answer_create_workspace_command,
};
use serde::de::DeserializeOwned;
use serde_json::Value;

use crate::command_reply::render_reply;
use crate::commands::agent_catalog_commands::handle_agent_catalog_command;
use crate::commands::agent_place_commands::handle_agent_place_command;
use crate::commands::attached_file_commands::handle_attached_file_command;
use crate::commands::backup_request_commands::handle_backup_request_command;
use crate::commands::command_areas::{
    CapabilityArea, CommandArea, MembershipArea, find_command_area,
};
use crate::commands::computer_permission_commands::handle_permission_command;
use crate::commands::network_reach_commands::handle_network_reach_command;
use crate::commands::protected_files_commands::handle_protected_files_command;
use crate::commands::requirement_review_commands::handle_requirement_review_command;
use crate::node::Node;
use crate::node_error::NodeError;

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
            let parsed = parse_command(name, command)?;
            account_commands::handle_account_command(node, parsed).await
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
            let parsed = parse_command(name, command)?;
            pairing_commands::handle_pairing_command(node, parsed).await
        }
        CommandArea::Membership(membership) => {
            run_membership_command(node, membership, name, command).await
        }
        CommandArea::Project => {
            let parsed = parse_command(name, command)?;
            project_commands::handle_project_command(node, parsed).await
        }
        CommandArea::Library => {
            let parsed = parse_command(name, command)?;
            library_commands::handle_library_command(node, parsed).await
        }
        CommandArea::LibraryEdit => {
            let parsed = parse_command(name, command)?;
            library_edits::handle_library_edit_command(node, parsed).await
        }
        CommandArea::Workflow => {
            let parsed = parse_command(name, command)?;
            workflow_commands::handle_workflow_command(node, parsed).await
        }
        CommandArea::AgonChat => {
            let parsed = parse_command(name, command)?;
            agon_chat_commands::handle_agon_chat_command(node, parsed).await
        }
        CommandArea::AgentCatalog => {
            handle_agent_catalog_command(&parse_command(name, command)?)
        }
        CommandArea::Task => {
            let parsed = parse_command(name, command)?;
            task_commands::handle_task_command(node, parsed).await
        }
        CommandArea::Run => {
            let parsed = parse_command(name, command)?;
            run_commands::handle_run_command(node, parsed).await
        }
        CommandArea::Live => {
            let parsed = parse_command(name, command)?;
            live_commands::handle_live_command(node, parsed).await
        }
        CommandArea::Terminal => {
            let parsed = parse_command(name, command)?;
            terminal_commands::handle_terminal_command(node, parsed).await
        }
        CommandArea::File => {
            let parsed = parse_command(name, command)?;
            file_commands::handle_file_command(node, parsed).await
        }
        CommandArea::Approval => {
            let parsed = parse_command(name, command)?;
            approval_commands::handle_approval_command(node, parsed).await
        }
        CommandArea::Runner => {
            let parsed = parse_command(name, command)?;
            runner_commands::handle_runner_command(node, parsed).await
        }
        CommandArea::AgentPlace => {
            let parsed = parse_command(name, command)?;
            handle_agent_place_command(node, &parsed).await
        }
        CommandArea::Deletion => {
            let parsed = parse_command(name, command)?;
            deletion_commands::handle_deletion_command(node, parsed).await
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
            let parsed = parse_command(name, command)?;
            device_commands::handle_device_command(node, parsed).await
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
            let parsed = parse_command(name, command)?;
            hosted_account::create_hosted_account(node, parsed).await
        }
        #[cfg(not(feature = "app-server"))]
        CapabilityArea::HostedAccount => Err(NodeError::HostingUnavailable),
        #[cfg(feature = "runner")]
        CapabilityArea::AgentLogin => {
            let parsed = parse_command(name, command)?;
            agent_login_commands::handle_agent_login_command(node, parsed)
                .await
        }
        #[cfg(not(feature = "runner"))]
        CapabilityArea::AgentLogin => Err(NodeError::RunnerUnavailable),
        CapabilityArea::ServerBackup => {
            let parsed = parse_command(name, command)?;
            server_backup_commands::handle_server_backup_command(node, parsed)
                .await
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
