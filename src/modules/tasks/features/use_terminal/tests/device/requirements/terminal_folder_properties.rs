use std::fs;
use std::path::{Path, PathBuf};

use proptest::prelude::*;
use serde_json::Value;

use crate::support::error_description::describe;
use crate::support::requirements::agent_programs::install_program;
use crate::support::requirements::communication_properties::{
    MACHINE_PATTERN, PROPERTY_CASES,
};
use crate::support::requirements::fleet::{CLIENT_DEVICE_NAME, Fleet};
use crate::support::requirements::project_files_world::wait_until_reachable;
use crate::support::requirements::terminal_shells::OpenedShell;
use crate::support::requirements::terminal_world::describe_task_opening;
use crate::support::simulated_engine::SimulatedEngine;
use crate::use_terminal::device::requirements::terminal_place_steps::{
    ENGINE_PROGRAM, start_placed_run,
};

const DOCKER_PLACE: &str = "container";
const THIS_COMPUTER_PLACE: &str = "local_process";
const SEARCH_RECORD_NAME: &str = "container-search";
const TASK_TITLE: &str = "Fix login";
const TASK_FOLDER_GONE: &str = "folder of this task no longer exists";
const NO_SHRINKING: u32 = 0;

struct TaskOnRunner {
    fleet: Fleet,
    opening: Value,
    task_folder: PathBuf,
    engine: SimulatedEngine,
}

fn start_task_in(
    place: &'static str,
    runner_name: &str,
) -> Result<TaskOnRunner, String> {
    let mut fleet = Fleet::start()?;
    let (engine, watched) =
        start_placed_run(&mut fleet, runner_name, TASK_TITLE, place)?;
    wait_until_reachable(&fleet, runner_name)?;
    let task_folder = watched.wait_for_task_folder(&fleet)?;
    let runner_id = &fleet.runner(runner_name)?.device_id;
    let opening = describe_task_opening(runner_id, &watched.run_id);
    Ok(TaskOnRunner {
        fleet,
        opening,
        task_folder,
        engine,
    })
}

fn find_every_task_in(
    container: &str,
    engine: &SimulatedEngine,
    home: &Path,
) -> Result<(), String> {
    let engine_program = engine.describe_program();
    let script = format!(
        "#!/bin/sh\ncase \"$1 $4\" in\n\
         \"ps \"*task-folder=*)\n\
         echo \"$4\" > \"$HOME/{SEARCH_RECORD_NAME}\"\n\
         echo {container}; exit;;\n\
         \"exec \"*) echo \"inside $6 at $5\"; exec /bin/sh;;\n\
         esac\n{engine_program}"
    );
    install_program(home, ENGINE_PROGRAM, &script)
}

fn check_live_container_is_entered(
    runner_name: &str,
    container: &str,
) -> Result<(), String> {
    let mut task = start_task_in(DOCKER_PLACE, runner_name)?;
    let home = task.fleet.runner(runner_name)?.home.path().to_path_buf();
    find_every_task_in(container, &task.engine, &home)?;
    let shell = OpenedShell::open_with(
        &mut task.fleet,
        CLIENT_DEVICE_NAME,
        &task.opening,
    )?;
    let expected = format!("inside {container} at /workspace");
    shell.wait_for_line_starting_with(&mut task.fleet, &expected)?;

    let search =
        fs::read_to_string(home.join(SEARCH_RECORD_NAME)).map_err(describe)?;
    let folder_text = task.task_folder.display().to_string();
    if !search.trim_end().ends_with(&folder_text) {
        return Err(format!("the engine was asked for {search}"));
    }
    Ok(())
}

fn check_gone_folder_is_said(runner_name: &str) -> Result<(), String> {
    let mut task = start_task_in(THIS_COMPUTER_PLACE, runner_name)?;
    let moved_folder = task.fleet.runner_data_folder(runner_name)?;
    fs::rename(&task.task_folder, moved_folder.join("moved"))
        .map_err(describe)?;
    let opened = OpenedShell::open_with(
        &mut task.fleet,
        CLIENT_DEVICE_NAME,
        &task.opening,
    );
    match opened {
        Err(problem) if problem.contains(TASK_FOLDER_GONE) => Ok(()),
        other => Err(format!("the terminal opened as {other:?}")),
    }
}

proptest! {
    #![proptest_config(ProptestConfig {
        cases: PROPERTY_CASES,
        max_shrink_iters: NO_SHRINKING,
        ..ProptestConfig::default()
    })]

    #[test]
    fn test_describe_shell_property_a_live_container_is_entered(
        runner_name in MACHINE_PATTERN,
        container in "[a-f0-9]{12}",
    ) {
        let outcome =
            check_live_container_is_entered(&runner_name, &container);
        prop_assert_eq!(outcome, Ok(()));
    }

    #[test]
    fn test_find_run_folder_property_a_gone_folder_is_said(
        runner_name in MACHINE_PATTERN,
    ) {
        prop_assert_eq!(check_gone_folder_is_said(&runner_name), Ok(()));
    }
}
