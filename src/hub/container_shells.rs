use std::collections::BTreeMap;
use std::path::Path;

use crate::command_specification::CommandSpecification;
use crate::sandbox::{ContainerEngine, engine_program};
use crate::workspace_mounts::CONTAINER_WORKSPACE_DIRECTORY;

const TASK_FOLDER_LABEL: &str = "agents-orchestration.task-folder";
const CONTAINER_SHELL: &str = "sh";

#[must_use]
pub(crate) fn describe_task_folder_label(task_folder: &Path) -> String {
    format!("{TASK_FOLDER_LABEL}={}", task_folder.display())
}

#[must_use]
pub fn describe_container_search(
    engine: ContainerEngine,
    task_folder: &Path,
) -> CommandSpecification {
    let label = describe_task_folder_label(task_folder);
    let filter = format!("label={label}");
    describe_engine_command(engine, &["ps", "--quiet", "--filter", &filter])
}

#[must_use]
pub fn describe_container_shell(
    engine: ContainerEngine,
    container_id: &str,
) -> CommandSpecification {
    describe_engine_command(
        engine,
        &[
            "exec",
            "--interactive",
            "--tty",
            "--workdir",
            CONTAINER_WORKSPACE_DIRECTORY,
            container_id,
            CONTAINER_SHELL,
        ],
    )
}

pub(crate) fn describe_engine_command(
    engine: ContainerEngine,
    arguments: &[&str],
) -> CommandSpecification {
    CommandSpecification {
        program: engine_program(engine).to_owned(),
        arguments: arguments.iter().map(ToString::to_string).collect(),
        environment: BTreeMap::new(),
        working_directory: None,
    }
}
