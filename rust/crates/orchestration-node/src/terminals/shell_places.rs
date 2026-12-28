use std::collections::BTreeMap;
use std::env;
use std::fmt::Display;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use orchestration_core::agent_place::AgentPlace;
use orchestration_core::identifiers::TaskId;
use orchestration_hub::command_specification::CommandSpecification;
use orchestration_hub::container_shells::{
    describe_container_search, describe_container_shell,
};
use orchestration_hub::program_questions::{ProgramAnswer, ask_program};
use orchestration_hub::task_folder_names::is_folder_of_run;
use orchestration_hub::task_mounts::find_task_mounts;
use orchestration_hub::task_places::read_task_place;
use orchestration_hub::worktree_roots::WorktreeRoots;
use orchestration_runner::run_guard::RunGuard;

use crate::live_link_messages::TerminalPlace;
use crate::node_error::NodeError;
use crate::runner_bridge::{ENGINE_ANSWER_LIMIT, choose_engine, name_engine};
use crate::runner_settings::ContainerEngineChoice;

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

#[derive(Debug)]
pub(crate) struct ShellSurroundings {
    pub(crate) roots: WorktreeRoots,
    pub(crate) offered_engine: Option<ContainerEngineChoice>,
    pub(crate) guard: Option<RunGuard>,
}

pub(super) fn describe_shell(
    place: TerminalPlace,
    surroundings: &ShellSurroundings,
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
            let worktrees_root = &surroundings.roots.worktrees_root;
            let folder = find_run_folder(worktrees_root, task_id, run_number)?
                .ok_or(NodeError::TaskFolderGone)?;
            describe_task_shell(folder, surroundings)
        }
    }
}

pub(crate) fn refuse_shell(problem: impl Display) -> NodeError {
    NodeError::ShellNotStarted(problem.to_string())
}

fn describe_task_shell(
    folder: PathBuf,
    surroundings: &ShellSurroundings,
) -> Result<CommandSpecification, NodeError> {
    let offered_engine = surroundings.offered_engine;
    let works_on_this_computer = match read_task_place(&folder)? {
        Some(noted_place) => noted_place == AgentPlace::LocalProcess,
        None => offered_engine.is_none(),
    };
    if works_on_this_computer {
        return describe_guarded_shell(folder, surroundings);
    }
    let engine = offered_engine.ok_or(NodeError::TaskContainerGone)?;
    find_container_shell(engine, &folder)
}

fn describe_guarded_shell(
    folder: PathBuf,
    surroundings: &ShellSurroundings,
) -> Result<CommandSpecification, NodeError> {
    let mounts = find_task_mounts(&folder, &surroundings.roots.cache_root)
        .map_err(refuse_shell)?;
    let shell = describe_local_shell(folder);
    let guarded_shell = surroundings
        .guard
        .as_ref()
        .map(|guard| guard.protect_command(&shell, &mounts))
        .transpose()
        .map_err(refuse_shell)?;
    Ok(guarded_shell.unwrap_or(shell))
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
    engine: ContainerEngineChoice,
    folder: &Path,
) -> Result<CommandSpecification, NodeError> {
    let container_engine = choose_engine(engine);
    let search = describe_container_search(container_engine, folder);
    let answer = ask_program(&search, ENGINE_ANSWER_LIMIT);
    let Ok(Some(ProgramAnswer {
        has_succeeded: true,
        printed_text,
    })) = answer
    else {
        return Err(NodeError::SilentEngine(name_engine(engine)));
    };

    let container_id = printed_text
        .lines()
        .next()
        .ok_or(NodeError::TaskContainerGone)?;
    Ok(describe_container_shell(container_engine, container_id))
}
