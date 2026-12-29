use orchestration_hub::command_specification::CommandSpecification;
use orchestration_hub::container_network::ContainerNetwork;
use orchestration_hub::sandbox::ContainerSettings;
use orchestration_hub::workspace_mounts::WorkspaceMounts;
use proptest::prelude::*;

use crate::sandbox_support::{
    any_inner_command, any_mounts, any_settings, wrap_in_container,
};

type ContainerCaseParts = (
    (ContainerSettings, &'static str),
    CommandSpecification,
    WorkspaceMounts,
);

#[derive(Clone, Debug)]
pub struct ContainerCase {
    pub settings: ContainerSettings,
    pub program: &'static str,
    pub command: CommandSpecification,
    pub mounts: WorkspaceMounts,
}

fn assemble_container_case(parts: ContainerCaseParts) -> ContainerCase {
    let ((settings, program), command, mounts) = parts;
    ContainerCase {
        settings,
        program,
        command,
        mounts,
    }
}

pub fn any_container_case() -> impl Strategy<Value = ContainerCase> {
    (any_settings(), any_inner_command(), any_mounts())
        .prop_map(assemble_container_case)
}

pub fn wrap_case_or_fail(
    case: &ContainerCase,
    network: &ContainerNetwork,
) -> Result<CommandSpecification, TestCaseError> {
    wrap_in_container(&case.settings, &case.command, &case.mounts, network)
        .map_err(|problem| TestCaseError::fail(problem.to_string()))
}
