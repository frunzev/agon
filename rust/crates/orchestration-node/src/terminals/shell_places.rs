use std::collections::BTreeMap;
use std::env;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;

use orchestration_core::identifiers::TaskId;
use orchestration_hub::command_specification::CommandSpecification;
use orchestration_hub::container_shells::{
    describe_container_search, describe_container_shell,
};
use orchestration_hub::sandbox::{ContainerEngine, engine_program};
use orchestration_hub::task_folder_names::is_folder_of_run;

use crate::live_link_messages::TerminalPlace;
use crate::node_error::NodeError;
use crate::runner_bridge::is_program_on_path;

const CONTAINER_ENGINES: [ContainerEngine; 2] =
    [ContainerEngine::Docker, ContainerEngine::Podman];
const TERMINAL_KIND_VARIABLE: &str = "TERM";
const TERMINAL_KIND: &str = "vt100";
#[cfg(unix)]
const SHELL_VARIABLE: &str = "SHELL";
#[cfg(unix)]
const FALLBACK_SHELL: &str = "/bin/sh";
#[cfg(unix)]
const SHELL_ARGUMENTS: &[&str] = &["-l"];
#[cfg(not(unix))]
const SHELL_VARIABLE: &str = "COMSPEC";
#[cfg(not(unix))]
const FALLBACK_SHELL: &str = "cmd.exe";
#[cfg(not(unix))]
const SHELL_ARGUMENTS: &[&str] = &[];

pub(super) fn describe_shell(
    place: TerminalPlace,
    worktrees_root: &Path,
) -> Result<CommandSpecification, NodeError> {
    match place {
        TerminalPlace::HomeFolder => {
            let home = env::home_dir().ok_or(NodeError::NoHomeFolder)?;
            Ok(describe_local_shell(home))
        }
        TerminalPlace::TaskFolder {
            task_id,
            run_number,
        } => {
            let folder = find_run_folder(worktrees_root, task_id, run_number)?
                .ok_or(NodeError::TaskFolderGone)?;
            if let Some(shell) = find_container_shell(&folder)? {
                return Ok(shell);
            }
            Ok(describe_local_shell(folder))
        }
    }
}

fn describe_local_shell(folder: PathBuf) -> CommandSpecification {
    let program =
        env::var(SHELL_VARIABLE).unwrap_or_else(|_| FALLBACK_SHELL.to_owned());
    CommandSpecification {
        program,
        arguments: SHELL_ARGUMENTS.iter().map(ToString::to_string).collect(),
        environment: BTreeMap::from([(
            TERMINAL_KIND_VARIABLE.to_owned(),
            TERMINAL_KIND.to_owned(),
        )]),
        working_directory: Some(folder),
    }
}

fn find_run_folder(
    worktrees_root: &Path,
    task_id: TaskId,
    run_number: u32,
) -> Result<Option<PathBuf>, NodeError> {
    let entries = match fs::read_dir(worktrees_root) {
        Ok(entries) => entries,
        Err(problem) if problem.kind() == io::ErrorKind::NotFound => {
            return Ok(None);
        }
        Err(problem) => return Err(problem.into()),
    };
    for entry in entries {
        let entry = entry?;
        let folder_name = entry.file_name();
        let folder_name = folder_name.to_string_lossy();
        let is_of_run = is_folder_of_run(&folder_name, task_id, run_number);
        if is_of_run && entry.file_type()?.is_dir() {
            return Ok(Some(entry.path().canonicalize()?));
        }
    }
    Ok(None)
}

fn find_container_shell(
    folder: &Path,
) -> Result<Option<CommandSpecification>, NodeError> {
    for engine in CONTAINER_ENGINES {
        if !is_program_on_path(engine_program(engine)) {
            continue;
        }
        let search = describe_container_search(engine, folder);
        let answer = Command::new(&search.program)
            .args(&search.arguments)
            .output()?;
        let listed = String::from_utf8_lossy(&answer.stdout);
        if let (true, Some(container_id)) =
            (answer.status.success(), listed.lines().next())
        {
            return Ok(Some(describe_container_shell(engine, container_id)));
        }
    }
    Ok(None)
}
