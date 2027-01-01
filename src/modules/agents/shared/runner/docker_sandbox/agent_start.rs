use agon_shared::files::is_plain_absolute_path;
use agon_shared::processes::CommandSpecification;

use super::agent_sandbox::AgentSandbox;
use super::machine_commands::AgentInput;
use super::sandbox_error::SandboxError;
use crate::agents::shared::{SandboxKind, WorkspaceMounts};

pub fn start_in_place(
    sandbox: &AgentSandbox,
    mounts: &WorkspaceMounts,
    input: AgentInput,
    agent: &CommandSpecification,
) -> Result<CommandSpecification, SandboxError> {
    let task_folder = &mounts.task_folder;
    if !is_plain_absolute_path(task_folder) {
        let task_folder = task_folder.clone();
        return Err(SandboxError::UnsafeWorkspaceDirectory(task_folder));
    }
    match sandbox.kind {
        SandboxKind::LocalProcess => Ok(CommandSpecification {
            environment: sandbox.environment.clone(),
            working_directory: Some(task_folder.clone()),
            ..agent.clone()
        }),
        SandboxKind::Container => {
            let machine =
                sandbox.machine.as_ref().ok_or(SandboxError::NotOpen)?;
            Ok(sandbox.engine.describe_agent_start(machine, input, agent))
        }
        SandboxKind::MicroVirtualMachine => {
            Err(SandboxError::KindNotSupported)
        }
    }
}
