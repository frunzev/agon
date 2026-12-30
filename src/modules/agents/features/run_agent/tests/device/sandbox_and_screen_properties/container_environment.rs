use std::collections::BTreeMap;

use agon_modules::agents::{
    ContainerNetwork, ContainerSettings, WorkspaceMounts,
};
use agon_shared::processes::CommandSpecification;
use proptest::prelude::*;

use crate::run_agent::device::sandbox_support::wrap_in_container;

pub type Environment = BTreeMap<String, String>;

pub struct WrappedSecrets {
    pub command: CommandSpecification,
    pub wrapped: CommandSpecification,
}

pub fn command_with(environment: Environment) -> CommandSpecification {
    CommandSpecification {
        program: "codex".to_owned(),
        arguments: vec!["exec".to_owned()],
        environment,
        working_directory: None,
    }
}

pub fn wrap_with_secrets(
    settings: &ContainerSettings,
    mounts: &WorkspaceMounts,
    environment: &Environment,
) -> Result<WrappedSecrets, TestCaseError> {
    let command = command_with(environment.clone());
    let wrapped = wrap_in_container(
        settings,
        &command,
        mounts,
        &ContainerNetwork::Closed,
    )
    .map_err(|problem| TestCaseError::fail(problem.to_string()))?;
    Ok(WrappedSecrets { command, wrapped })
}

pub fn run_in_task_folder(
    command: CommandSpecification,
    mounts: &WorkspaceMounts,
) -> CommandSpecification {
    CommandSpecification {
        working_directory: Some(mounts.task_folder.clone()),
        ..command
    }
}
