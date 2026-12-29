use orchestration_core::agent_choice::AgentChoice;
use orchestration_core::agent_kind_label::describe_agent_kind;
use orchestration_core::approval::ApprovalPolicy;
use orchestration_core::device::SandboxKind;
use orchestration_core::protected_files::ProtectedFiles;
use orchestration_core::workflow::AgentKind;
use orchestration_hub::agent_command::{
    AgentCommandError, ClaudeControlCommand, PermissionAnswerer,
    build_agent_command, build_claude_control_command,
    choose_permission_answerer,
};
use orchestration_hub::command_specification::CommandSpecification;
use orchestration_hub::local_process_guard::hides_from_local_processes;
use orchestration_hub::project_folder_options::add_project_folders;
use orchestration_hub::protected_files_settings::add_protected_files_settings;
use orchestration_hub::sandbox::{
    SandboxError, wrap_in_sandbox, wrap_in_sandbox_keeping_input_open,
};
use orchestration_hub::workspace_mounts::WorkspaceMounts;
use thiserror::Error;

use crate::agent_sandbox::AgentSandbox;

#[derive(Clone, Debug, PartialEq, Eq, Error)]
pub enum StepCommandError {
    #[error(transparent)]
    Agent(#[from] AgentCommandError),
    #[error(transparent)]
    Sandbox(#[from] SandboxError),
    #[error(
        "{agent} can't be kept away from every hidden file when it runs on \
         this computer, so the run was refused: run the task in Docker, or \
         remove patterns such as ~/**/*.pem from the hidden files in \
         Settings"
    )]
    FilesCannotBeProtected { agent: &'static str },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StepCommand {
    PromptInArguments(CommandSpecification),
    PromptOnInput(ClaudeControlCommand),
}

pub fn build_step_command(
    sandbox: &AgentSandbox,
    mounts: &WorkspaceMounts,
    choice: &AgentChoice,
    approval_policy: ApprovalPolicy,
    protected_files: &ProtectedFiles,
    prompt: &str,
    session: Option<&str>,
) -> Result<StepCommand, StepCommandError> {
    let agent = choice.agent;
    ensure_files_stay_protected(agent, sandbox.kind, protected_files)?;

    match choose_permission_answerer(agent, approval_policy) {
        PermissionAnswerer::AgentFlags => {
            let agent_command =
                build_agent_command(choice, prompt, session, sandbox.kind)?;
            let prepared_command = if agent == AgentKind::ClaudeCode {
                prepare_claude_command(&agent_command, mounts, protected_files)
            } else {
                agent_command
            };
            let command =
                wrap_closing_input(sandbox, mounts, prepared_command)?;
            Ok(StepCommand::PromptInArguments(command))
        }
        PermissionAnswerer::Person => {
            let control =
                build_claude_control_command(choice, prompt, session)?;
            let prepared_command = prepare_claude_command(
                &control.command,
                mounts,
                protected_files,
            );
            let command =
                wrap_keeping_input_open(sandbox, mounts, prepared_command)?;
            Ok(StepCommand::PromptOnInput(ClaudeControlCommand {
                command,
                prompt_line: control.prompt_line,
            }))
        }
    }
}

fn ensure_files_stay_protected(
    agent: AgentKind,
    sandbox_kind: SandboxKind,
    protected_files: &ProtectedFiles,
) -> Result<(), StepCommandError> {
    let has_own_deny_list = agent == AgentKind::ClaudeCode;
    let runs_on_this_computer = sandbox_kind == SandboxKind::LocalProcess;
    let has_open_files = !protected_files.patterns.is_empty()
        && !hides_from_local_processes(protected_files);
    if !has_own_deny_list && runs_on_this_computer && has_open_files {
        let agent = describe_agent_kind(agent);
        return Err(StepCommandError::FilesCannotBeProtected { agent });
    }
    Ok(())
}

fn prepare_claude_command(
    claude_command: &CommandSpecification,
    mounts: &WorkspaceMounts,
    protected_files: &ProtectedFiles,
) -> CommandSpecification {
    let protected_command =
        add_protected_files_settings(claude_command, protected_files);
    add_project_folders(&protected_command, &mounts.project_folders)
}

fn wrap_closing_input(
    sandbox: &AgentSandbox,
    mounts: &WorkspaceMounts,
    agent_command: CommandSpecification,
) -> Result<CommandSpecification, SandboxError> {
    wrap_in_sandbox(
        sandbox.kind,
        &sandbox.container,
        &with_sandbox_environment(sandbox, agent_command),
        mounts,
        &sandbox.network,
    )
}

fn wrap_keeping_input_open(
    sandbox: &AgentSandbox,
    mounts: &WorkspaceMounts,
    agent_command: CommandSpecification,
) -> Result<CommandSpecification, SandboxError> {
    wrap_in_sandbox_keeping_input_open(
        sandbox.kind,
        &sandbox.container,
        &with_sandbox_environment(sandbox, agent_command),
        mounts,
        &sandbox.network,
    )
}

fn with_sandbox_environment(
    sandbox: &AgentSandbox,
    agent_command: CommandSpecification,
) -> CommandSpecification {
    CommandSpecification {
        environment: sandbox.environment.clone(),
        ..agent_command
    }
}
