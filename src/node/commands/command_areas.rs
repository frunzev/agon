use agon_modules::workspaces::{
    CHOOSE_DEVICES_COMMAND_NAMES, CREATE_WORKSPACE_COMMAND_NAMES,
};

use super::{
    account_commands, agent_catalog_commands, agent_place_commands,
    agon_chat_commands, approval_commands, attached_file_commands,
    backup_request_commands, computer_permission_commands, deletion_commands,
    device_commands, file_commands, library_commands, library_edits,
    live_commands, network_reach_commands, pairing_commands, project_commands,
    protected_files_commands, requirement_review_commands, run_commands,
    runner_commands, server_backup_commands, task_commands, terminal_commands,
    workflow_commands,
};
use crate::node_error::NodeError;

const HOSTED_ACCOUNT_COMMAND_NAMES: [&str; 1] = ["create_hosted_account"];

const AGENT_LOGIN_COMMAND_NAMES: [&str; 8] = [
    "agent_login_status",
    "start_agent_login",
    "read_agent_login",
    "type_agent_login",
    "stop_agent_login",
    "remove_agent_subscription",
    "save_agent_api_key",
    "forget_agent_credential",
];

#[derive(Clone, Copy, Debug)]
pub(super) enum CapabilityArea {
    HostedAccount,
    AgentLogin,
    ServerBackup,
}

#[derive(Clone, Copy, Debug)]
pub(super) enum MembershipArea {
    Device,
    CreateWorkspace,
    ChooseDevices,
}

#[derive(Clone, Copy, Debug)]
pub(super) enum CommandArea {
    Account,
    Capability(CapabilityArea),
    Pairing,
    Membership(MembershipArea),
    Project,
    Library,
    LibraryEdit,
    Workflow,
    AgentCatalog,
    AgonChat,
    Task,
    Run,
    Live,
    File,
    Terminal,
    Approval,
    Runner,
    AgentPlace,
    Deletion,
    ProtectedFiles,
    RequirementReview,
    BackupRequest,
    AttachedFile,
    NetworkReach,
    ComputerPermission,
}

const COMMAND_AREAS: [(CommandArea, &[&str]); 29] = [
    (
        CommandArea::ComputerPermission,
        &computer_permission_commands::COMPUTER_PERMISSION_COMMAND_NAMES,
    ),
    (
        CommandArea::NetworkReach,
        &network_reach_commands::NETWORK_REACH_COMMAND_NAMES,
    ),
    (
        CommandArea::Account,
        &account_commands::ACCOUNT_COMMAND_NAMES,
    ),
    (
        CommandArea::Capability(CapabilityArea::HostedAccount),
        &HOSTED_ACCOUNT_COMMAND_NAMES,
    ),
    (
        CommandArea::Pairing,
        &pairing_commands::PAIRING_COMMAND_NAMES,
    ),
    (
        CommandArea::Membership(MembershipArea::Device),
        &device_commands::DEVICE_COMMAND_NAMES,
    ),
    (
        CommandArea::Membership(MembershipArea::CreateWorkspace),
        &CREATE_WORKSPACE_COMMAND_NAMES,
    ),
    (
        CommandArea::Membership(MembershipArea::ChooseDevices),
        &CHOOSE_DEVICES_COMMAND_NAMES,
    ),
    (
        CommandArea::Project,
        &project_commands::PROJECT_COMMAND_NAMES,
    ),
    (
        CommandArea::Library,
        &library_commands::LIBRARY_COMMAND_NAMES,
    ),
    (
        CommandArea::LibraryEdit,
        &library_edits::LIBRARY_EDIT_COMMAND_NAMES,
    ),
    (
        CommandArea::Workflow,
        &workflow_commands::WORKFLOW_COMMAND_NAMES,
    ),
    (
        CommandArea::AgonChat,
        &agon_chat_commands::AGON_CHAT_COMMAND_NAMES,
    ),
    (
        CommandArea::AgentCatalog,
        &agent_catalog_commands::AGENT_CATALOG_COMMAND_NAMES,
    ),
    (CommandArea::Task, &task_commands::TASK_COMMAND_NAMES),
    (CommandArea::Run, &run_commands::RUN_COMMAND_NAMES),
    (CommandArea::Live, &live_commands::LIVE_COMMAND_NAMES),
    (CommandArea::File, &file_commands::FILE_COMMAND_NAMES),
    (
        CommandArea::Terminal,
        &terminal_commands::TERMINAL_COMMAND_NAMES,
    ),
    (
        CommandArea::Approval,
        &approval_commands::APPROVAL_COMMAND_NAMES,
    ),
    (CommandArea::Runner, &runner_commands::RUNNER_COMMAND_NAMES),
    (
        CommandArea::AgentPlace,
        &agent_place_commands::AGENT_PLACE_COMMAND_NAMES,
    ),
    (
        CommandArea::Capability(CapabilityArea::AgentLogin),
        &AGENT_LOGIN_COMMAND_NAMES,
    ),
    (
        CommandArea::Capability(CapabilityArea::ServerBackup),
        &server_backup_commands::SERVER_BACKUP_COMMAND_NAMES,
    ),
    (
        CommandArea::Deletion,
        &deletion_commands::DELETION_COMMAND_NAMES,
    ),
    (
        CommandArea::ProtectedFiles,
        &protected_files_commands::PROTECTED_FILES_COMMAND_NAMES,
    ),
    (
        CommandArea::RequirementReview,
        &requirement_review_commands::REQUIREMENT_REVIEW_COMMAND_NAMES,
    ),
    (
        CommandArea::BackupRequest,
        &backup_request_commands::BACKUP_REQUEST_COMMAND_NAMES,
    ),
    (
        CommandArea::AttachedFile,
        &attached_file_commands::ATTACHED_FILE_COMMAND_NAMES,
    ),
];

#[must_use]
pub fn command_names() -> Vec<&'static str> {
    let mut names = Vec::new();
    for (_, area_names) in COMMAND_AREAS {
        names.extend_from_slice(area_names);
    }
    names
}

pub(super) fn find_command_area(name: &str) -> Result<CommandArea, NodeError> {
    for (area, area_names) in COMMAND_AREAS {
        if area_names.contains(&name) {
            return Ok(area);
        }
    }
    Err(NodeError::UnknownCommand(name.to_owned()))
}
