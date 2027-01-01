use std::fs;
use std::time::Duration;

use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;
use serde_json::{Value, json};

use crate::support::error_description::describe;
use crate::support::requirements::backups_world::{
    ACTIVE_STANDING, BackupsWorld,
};
use crate::support::requirements::runners_steps::captured;
use crate::support::waiting::wait_for;

const RETURNING_LIMIT: Duration = Duration::from_secs(90);
const BROUGHT_ALONG: &str = "that it saved while it was cut off";

fn take_over_from(
    world: &mut BackupsWorld,
    former_name: &str,
    next_name: &str,
) -> Result<(), String> {
    world.start_observing();
    world.machine_mut(former_name)?.stop();
    world.wait_for_standing(next_name, ACTIVE_STANDING)
}

fn switch_to_former_server(
    world: &mut BackupsWorld,
    former_name: &str,
) -> Result<(), String> {
    world.machine_mut(former_name)?.start_again()?;
    world.wait_for_standing(former_name, ACTIVE_STANDING)
}

fn rename_task(
    world: &BackupsWorld,
    machine_name: &str,
    [title, new_title]: [&str; 2],
) -> Result<(), String> {
    let machine = world.machine(machine_name)?;
    let listing = machine.run(&json!({
        "command": "list_tasks",
        "workspace_id": world.workspace_id()?,
    }))?;
    let mut listed = listing["tasks"].as_array().into_iter().flatten();
    let entry = listed
        .find(|entry| entry["task"]["title"] == title)
        .ok_or_else(|| format!("{machine_name} lists no task {title}"))?;
    let described = world.describe_titled_task(new_title)?;
    machine.run(&json!({
        "command": "update_task",
        "task_id": entry["task"]["id"],
        "task": described["task"],
    }))?;
    Ok(())
}

fn lead_and_stop(
    world: &mut BackupsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let next_name = captured(captures, 0)?;
    take_over_from(world, &captured(captures, 1)?, &next_name)?;
    world.machine_mut(&next_name)?.stop();
    Ok(())
}

fn lead_rename_and_stop(
    world: &mut BackupsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let next_name = captured(captures, 0)?;
    take_over_from(world, &captured(captures, 1)?, &next_name)?;
    let titles = [&*captured(captures, 2)?, &*captured(captures, 3)?];
    rename_task(world, &next_name, titles)?;
    world.machine_mut(&next_name)?.stop();
    Ok(())
}

fn save_task_alone(
    world: &mut BackupsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let former_name = captured(captures, 1)?;
    switch_to_former_server(world, &former_name)?;
    world.save_task_from(&former_name, &captured(captures, 0)?)?;
    Ok(())
}

fn rename_task_alone(
    world: &mut BackupsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let former_name = captured(captures, 2)?;
    switch_to_former_server(world, &former_name)?;
    let titles = [&*captured(captures, 0)?, &*captured(captures, 1)?];
    rename_task(world, &former_name, titles)
}

fn check_log_tells(
    world: &mut BackupsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let machine_name = captured(captures, 0)?;
    let machine = world.machine(&machine_name)?;
    wait_for(RETURNING_LIMIT, "the log to tell of the changes", || {
        let log = machine.run(&json!({ "command": "list_audit" }))?;
        let entries = log["entries"].as_array().into_iter().flatten();
        let mut events = entries.filter_map(|entry| entry["event"].as_str());
        Ok(events
            .any(|event| event.contains(BROUGHT_ALONG))
            .then_some(()))
    })
}

fn check_keeps_own_version(
    world: &mut BackupsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let machine_name = captured(captures, 0)?;
    let folder = world.machine(&machine_name)?.kept_aside_folder();
    wait_for(RETURNING_LIMIT, "the own version in a file", || {
        let Ok(files) = fs::read_dir(&folder) else {
            return Ok(None);
        };
        for file in files {
            let path = file.map_err(describe)?.path();
            let state_bytes = fs::read(path).map_err(describe)?;
            let state: Value =
                serde_json::from_slice(&state_bytes).map_err(describe)?;
            let has_task = state["tasks"]
                .as_object()
                .is_some_and(|tasks| !tasks.is_empty());
            if has_task {
                return Ok(Some(()));
            }
        }
        Ok(None)
    })
}

pub const RETURNED_WORK_STEPS: &[StepDefinition<BackupsWorld>] = &[
    StepDefinition {
        pattern: "{string} took over from {string} and is off since then",
        handler: lead_and_stop,
    },
    StepDefinition {
        pattern: "{string} took over from {string}, renamed {string} to \
                  {string} and is off since then",
        handler: lead_rename_and_stop,
    },
    StepDefinition {
        pattern: "the user saves the task {string} on {string} once it is \
                  on again",
        handler: save_task_alone,
    },
    StepDefinition {
        pattern: "the user renames {string} to {string} on {string} once \
                  it is on again",
        handler: rename_task_alone,
    },
    StepDefinition {
        pattern: "the log says that {string} brought its changes",
        handler: check_log_tells,
    },
    StepDefinition {
        pattern: "{string} keeps its own version in a file",
        handler: check_keeps_own_version,
    },
];
