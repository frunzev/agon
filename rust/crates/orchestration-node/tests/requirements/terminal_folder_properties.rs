use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use proptest::prelude::*;
use serde_json::Value;

use crate::agent_programs::install_agent;
use crate::communication_properties::{MACHINE_PATTERN, PROPERTY_CASES};
use crate::fleet::{CLIENT_DEVICE_NAME, Fleet};
use crate::fleet_text::describe;
use crate::project_files_world::wait_until_reachable;
use crate::terminal_shells::OpenedShell;
use crate::terminal_world::describe_task_opening;
use crate::watched_runs::{plan_watched_step, start_run_on};

const ENGINE_PATH: &str = "installed-agents/docker";
const SEARCH_RECORD_NAME: &str = "container-search";
const EXECUTABLE_MODE: u32 = 0o755;
const TASK_TITLE: &str = "Fix login";
const TASK_FOLDER_GONE: &str = "folder of this task no longer exists";
const NO_SHRINKING: u32 = 0;

struct TaskOnRunner {
    fleet: Fleet,
    opening: Value,
    task_folder: PathBuf,
}

fn start_task(runner_name: &str) -> Result<TaskOnRunner, String> {
    let mut fleet = Fleet::start()?;
    let step = plan_watched_step();
    let watched = start_run_on(&mut fleet, runner_name, TASK_TITLE, step)?;
    wait_until_reachable(&fleet, runner_name)?;
    let task_folder = watched.wait_for_task_folder(&fleet)?;
    let runner_id = &fleet.runner(runner_name)?.device_id;
    let opening = describe_task_opening(runner_id, &watched.run_id);
    Ok(TaskOnRunner {
        fleet,
        opening,
        task_folder,
    })
}

fn install_fake_engine(home: &Path, container: &str) -> Result<(), String> {
    install_agent(home, "docker")?;
    let engine_path = home.join(ENGINE_PATH);
    let script = format!(
        "#!/bin/sh\ncase \"$1\" in\n\
         ps) echo \"$4\" > \"$HOME/{SEARCH_RECORD_NAME}\"\n\
         echo {container};;\n\
         exec) echo \"inside $6 at $5\"; exec /bin/sh;;\n\
         *) exit 1;;\nesac\n"
    );
    fs::write(&engine_path, script).map_err(describe)?;
    let executable = fs::Permissions::from_mode(EXECUTABLE_MODE);
    fs::set_permissions(&engine_path, executable).map_err(describe)
}

fn check_live_container_is_entered(
    runner_name: &str,
    container: &str,
) -> Result<(), String> {
    let mut task = start_task(runner_name)?;
    let home = task.fleet.runner(runner_name)?.home.path().to_path_buf();
    install_fake_engine(&home, container)?;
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
    let mut task = start_task(runner_name)?;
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
