use agon_modules::agents::{
    AGENT_CATALOG_COMMAND_NAMES, AGENT_LOGIN_COMMAND_NAMES,
    AGENT_PLACE_COMMAND_NAMES, AGON_CHAT_COMMAND_NAMES, RULE_COMMAND_NAMES,
    SKILL_COMMAND_NAMES,
};
use agon_modules::devices::{
    ACCOUNT_COMMAND_NAMES, BACKUP_REQUEST_COMMAND_NAMES,
    COMPUTER_PERMISSION_COMMAND_NAMES, DEVICE_COMMAND_NAMES,
    HOSTED_ACCOUNT_COMMAND_NAMES, NETWORK_REACH_COMMAND_NAMES, NodeError,
    PAIRING_COMMAND_NAMES, SERVER_BACKUP_COMMAND_NAMES,
};
use agon_modules::projects::{
    FILE_COMMAND_NAMES, PROJECT_COMMAND_NAMES, PROTECTED_FILES_COMMAND_NAMES,
    REQUIREMENT_REVIEW_COMMAND_NAMES,
};
use agon_modules::tasks::{
    APPROVAL_COMMAND_NAMES, ATTACHED_FILE_COMMAND_NAMES,
    CONFIRM_COMMAND_NAMES, LIVE_COMMAND_NAMES, RUN_COMMAND_NAMES,
    RUNNER_COMMAND_NAMES, TASK_COMMAND_NAMES, TERMINAL_COMMAND_NAMES,
};
use agon_modules::workflows::{
    SIGN_WORKFLOW_COMMAND_NAMES, WORKFLOW_COMMAND_NAMES,
};
use agon_modules::workspaces::{
    CHOOSE_DEVICES_COMMAND_NAMES, CREATE_WORKSPACE_COMMAND_NAMES,
};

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
    Skill,
    Rule,
    Workflow,
    WorkflowSignature,
    AgentCatalog,
    AgonChat,
    Task,
    Run,
    Live,
    File,
    Terminal,
    Approval,
    Confirm,
    Runner,
    AgentPlace,
    ProtectedFiles,
    RequirementReview,
    BackupRequest,
    AttachedFile,
    NetworkReach,
    ComputerPermission,
}

const COMMAND_AREAS: [(CommandArea, &[&str]); 30] = [
    (
        CommandArea::ComputerPermission,
        &COMPUTER_PERMISSION_COMMAND_NAMES,
    ),
    (CommandArea::NetworkReach, &NETWORK_REACH_COMMAND_NAMES),
    (CommandArea::Account, &ACCOUNT_COMMAND_NAMES),
    (
        CommandArea::Capability(CapabilityArea::HostedAccount),
        &HOSTED_ACCOUNT_COMMAND_NAMES,
    ),
    (CommandArea::Pairing, &PAIRING_COMMAND_NAMES),
    (
        CommandArea::Membership(MembershipArea::Device),
        &DEVICE_COMMAND_NAMES,
    ),
    (
        CommandArea::Membership(MembershipArea::CreateWorkspace),
        &CREATE_WORKSPACE_COMMAND_NAMES,
    ),
    (
        CommandArea::Membership(MembershipArea::ChooseDevices),
        &CHOOSE_DEVICES_COMMAND_NAMES,
    ),
    (CommandArea::Project, &PROJECT_COMMAND_NAMES),
    (CommandArea::Skill, &SKILL_COMMAND_NAMES),
    (CommandArea::Rule, &RULE_COMMAND_NAMES),
    (CommandArea::Workflow, &WORKFLOW_COMMAND_NAMES),
    (CommandArea::WorkflowSignature, &SIGN_WORKFLOW_COMMAND_NAMES),
    (CommandArea::AgonChat, &AGON_CHAT_COMMAND_NAMES),
    (CommandArea::AgentCatalog, &AGENT_CATALOG_COMMAND_NAMES),
    (CommandArea::Task, &TASK_COMMAND_NAMES),
    (CommandArea::Run, &RUN_COMMAND_NAMES),
    (CommandArea::Live, &LIVE_COMMAND_NAMES),
    (CommandArea::File, &FILE_COMMAND_NAMES),
    (CommandArea::Terminal, &TERMINAL_COMMAND_NAMES),
    (CommandArea::Approval, &APPROVAL_COMMAND_NAMES),
    (CommandArea::Confirm, &CONFIRM_COMMAND_NAMES),
    (CommandArea::Runner, &RUNNER_COMMAND_NAMES),
    (CommandArea::AgentPlace, &AGENT_PLACE_COMMAND_NAMES),
    (
        CommandArea::Capability(CapabilityArea::AgentLogin),
        &AGENT_LOGIN_COMMAND_NAMES,
    ),
    (
        CommandArea::Capability(CapabilityArea::ServerBackup),
        &SERVER_BACKUP_COMMAND_NAMES,
    ),
    (CommandArea::ProtectedFiles, &PROTECTED_FILES_COMMAND_NAMES),
    (
        CommandArea::RequirementReview,
        &REQUIREMENT_REVIEW_COMMAND_NAMES,
    ),
    (CommandArea::BackupRequest, &BACKUP_REQUEST_COMMAND_NAMES),
    (CommandArea::AttachedFile, &ATTACHED_FILE_COMMAND_NAMES),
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
