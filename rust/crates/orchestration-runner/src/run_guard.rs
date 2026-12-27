use std::path::PathBuf;

use orchestration_core::device::SandboxKind;
use orchestration_core::protected_files::ProtectedFiles;
use orchestration_hub::agent_command::ClaudeControlCommand;
use orchestration_hub::egress_proxy::EgressProxy;
use orchestration_hub::local_process_guard::{
    GUARDS_LOCAL_PROCESSES, GuardProblem, LocalProcessGuard,
    guard_local_process,
};
use orchestration_hub::workspace_mounts::WorkspaceMounts;

use crate::agent_sandbox::AgentSandbox;
use crate::run_error::RunError;
use crate::step_command::StepCommand;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HiddenFolders {
    pub home: PathBuf,
    pub runner_data: PathBuf,
}

pub(crate) struct RunGuard {
    process_guard: LocalProcessGuard,
    _egress_proxy: EgressProxy,
}

pub(crate) fn is_guarded(sandbox: &AgentSandbox) -> bool {
    GUARDS_LOCAL_PROCESSES && sandbox.kind == SandboxKind::LocalProcess
}

pub(crate) async fn start_run_guard(
    sandbox: &AgentSandbox,
    hidden_folders: &HiddenFolders,
    protected_files: &ProtectedFiles,
) -> Result<Option<RunGuard>, RunError> {
    if !is_guarded(sandbox) {
        return Ok(None);
    }
    let egress_proxy = EgressProxy::start(&sandbox.allowed_hosts)
        .await
        .map_err(RunError::NetworkNotLimited)?;
    let process_guard = LocalProcessGuard {
        home: hidden_folders.home.clone(),
        private_folders: vec![hidden_folders.runner_data.clone()],
        protected_files: protected_files.clone(),
        proxy_port: egress_proxy.port(),
    };
    Ok(Some(RunGuard {
        process_guard,
        _egress_proxy: egress_proxy,
    }))
}

impl RunGuard {
    pub(crate) fn protect(
        &self,
        step_command: StepCommand,
        mounts: &WorkspaceMounts,
    ) -> Result<StepCommand, GuardProblem> {
        match step_command {
            StepCommand::PromptInArguments(command) => {
                let guarded = guard_local_process(
                    &command,
                    mounts,
                    &self.process_guard,
                )?;
                Ok(StepCommand::PromptInArguments(guarded))
            }
            StepCommand::PromptOnInput(control) => {
                let guarded = guard_local_process(
                    &control.command,
                    mounts,
                    &self.process_guard,
                )?;
                Ok(StepCommand::PromptOnInput(ClaudeControlCommand {
                    command: guarded,
                    prompt_line: control.prompt_line,
                }))
            }
        }
    }
}
