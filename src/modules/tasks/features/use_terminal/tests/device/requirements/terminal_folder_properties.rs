use std::fs;

use agon_modules::agents::SANDBOX_WORKSPACE_DIRECTORY;
use proptest::prelude::*;
use serde_json::Value;

use crate::support::error_description::describe;
use crate::support::requirements::communication_properties::{
    MACHINE_PATTERN, PROPERTY_CASES,
};
use crate::support::requirements::fleet::{CLIENT_DEVICE_NAME, Fleet};
use crate::support::requirements::project_files_world::wait_until_reachable;
use crate::support::requirements::terminal_shells::OpenedShell;
use crate::support::requirements::terminal_world::describe_task_opening;
use crate::support::requirements::watched_runs::WatchedRun;
use crate::support::simulated_engine::SimulatedEngine;
use crate::use_terminal::device::requirements::terminal_place_steps::start_placed_run;

const SANDBOX_PLACE: &str = "container";
const THIS_COMPUTER_PLACE: &str = "local_process";
const WORKSPACE_NAME: &str = "workspace";
const TASK_TITLE: &str = "Fix login";
const TASK_FOLDER_GONE: &str = "folder of this task no longer exists";
const NO_SHRINKING: u32 = 0;

struct TaskOnRunner {
    fleet: Fleet,
    opening: Value,
    watched: WatchedRun,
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
    let runner_id = &fleet.runner(runner_name)?.device_id;
    let opening = describe_task_opening(runner_id, &watched.run_id);
    Ok(TaskOnRunner {
        fleet,
        opening,
        watched,
        engine,
    })
}

fn check_open_sandbox_is_entered(
    runner_name: &str,
    file_name: &str,
) -> Result<(), String> {
    let mut task = start_task_in(SANDBOX_PLACE, runner_name)?;
    let machines = task.engine.list_working_machines().map_err(describe)?;
    let [machine] = machines.as_slice() else {
        return Err(format!("the task works in {machines:?}"));
    };
    let workspace = machine.home.join(WORKSPACE_NAME);
    fs::write(workspace.join(file_name), "").map_err(describe)?;

    let shell = OpenedShell::open_with(
        &mut task.fleet,
        CLIENT_DEVICE_NAME,
        &task.opening,
    )?;
    shell.type_line(&mut task.fleet, "pwd; ls -1")?;

    shell.wait_for_line_starting_with(
        &mut task.fleet,
        SANDBOX_WORKSPACE_DIRECTORY,
    )?;
    shell.wait_for_line_starting_with(&mut task.fleet, file_name)?;
    Ok(())
}

fn check_gone_folder_is_said(runner_name: &str) -> Result<(), String> {
    let mut task = start_task_in(THIS_COMPUTER_PLACE, runner_name)?;
    let moved_folder = task.fleet.runner_data_folder(runner_name)?;
    let task_folder = task.watched.wait_for_task_folder(&task.fleet)?;
    fs::rename(task_folder, moved_folder.join("moved")).map_err(describe)?;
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
    fn test_describe_shell_property_an_open_sandbox_is_entered(
        runner_name in MACHINE_PATTERN,
        file_name in "made-up-[a-f0-9]{12}",
    ) {
        let outcome =
            check_open_sandbox_is_entered(&runner_name, &file_name);
        prop_assert_eq!(outcome, Ok(()));
    }

    #[test]
    fn test_find_run_folder_property_a_gone_folder_is_said(
        runner_name in MACHINE_PATTERN,
    ) {
        prop_assert_eq!(check_gone_folder_is_said(&runner_name), Ok(()));
    }
}
