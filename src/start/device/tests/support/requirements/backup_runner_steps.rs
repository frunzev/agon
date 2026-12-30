use std::fs;
use std::path::PathBuf;
use std::time::Duration;

use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;
use serde_json::json;
use uuid::Uuid;

use crate::support::error_description::describe;
use crate::support::requirements::agon_items::describe_task;
use crate::support::requirements::backups_world::BackupsWorld;
use crate::support::requirements::fleet::Fleet;
use crate::support::requirements::fleet_workflows::create_described_task;
use crate::support::requirements::runners_steps::captured;
use crate::support::waiting::wait_for;

const CLEANUP_LIMIT: Duration = Duration::from_secs(60);
const WORKTREES_FOLDER_NAME: &str = "worktrees";
const WORK_FILE_NAME: &str = "unpushed.txt";
const WORK_TEXT: &str = "work that was never pushed";
const TASK_DETAILS: &str = "Keep the work";
const NO_RUNNER: &str = "no runner is paired";

#[derive(Clone, Debug)]
pub struct HeldWork {
    task_id: Uuid,
    folder: PathBuf,
}

fn hold_work(
    world: &mut BackupsWorld,
    runner_name: &str,
    title: String,
    task_id: Uuid,
) -> Result<(), String> {
    let fleet = world.runner_fleet.as_ref().ok_or(NO_RUNNER)?;
    let worktrees = fleet
        .runner_data_folder(runner_name)?
        .join(WORKTREES_FOLDER_NAME);
    let folder = worktrees.join(format!("work-{}", task_id.simple()));
    fs::create_dir_all(&folder).map_err(describe)?;
    fs::write(folder.join(WORK_FILE_NAME), WORK_TEXT).map_err(describe)?;
    world.held_work.insert(title, HeldWork { task_id, folder });
    Ok(())
}

fn hold_unknown_work(
    world: &mut BackupsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let runner_name = captured(captures, 0)?;
    let title = captured(captures, 1)?;
    hold_work(world, &runner_name, title, Uuid::new_v4())
}

fn hold_saved_work(
    world: &mut BackupsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let runner_name = captured(captures, 0)?;
    let title = captured(captures, 1)?;
    let fleet = world.runner_fleet.as_ref().ok_or(NO_RUNNER)?;
    let task_id = save_task(fleet, &title)?;
    hold_work(world, &runner_name, title, task_id)
}

fn save_task(fleet: &Fleet, title: &str) -> Result<Uuid, String> {
    let task = describe_task(fleet, title, TASK_DETAILS);
    let task_id = create_described_task(fleet, &task)?;
    task_id.parse().map_err(describe)
}

fn find_held_work(
    world: &BackupsWorld,
    title: &str,
) -> Result<HeldWork, String> {
    let held_work = world.held_work.get(title).cloned();
    held_work.ok_or_else(|| format!("no runner holds work of {title}"))
}

fn delete_task(
    world: &mut BackupsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    world.start_observing();
    let held = find_held_work(world, &captured(captures, 0)?)?;
    let fleet = world.runner_fleet.as_ref().ok_or(NO_RUNNER)?;
    fleet.run(&json!({
        "command": "delete_task",
        "task_id": held.task_id,
    }))?;
    Ok(())
}

fn check_work_goes(
    world: &mut BackupsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let held = find_held_work(world, &captured(captures, 0)?)?;
    wait_for(CLEANUP_LIMIT, "the deleted task's work to go", || {
        Ok((!held.folder.exists()).then_some(()))
    })
}

fn check_work_stays(
    world: &mut BackupsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let held = find_held_work(world, &captured(captures, 0)?)?;
    let work_file = held.folder.join(WORK_FILE_NAME);
    let kept_text = fs::read_to_string(work_file).map_err(describe)?;
    if kept_text != WORK_TEXT {
        return Err(format!("the work reads {kept_text}"));
    }
    Ok(())
}

pub const BACKUP_RUNNER_STEPS: &[StepDefinition<BackupsWorld>] = &[
    StepDefinition {
        pattern: "{string} holds work of {string}, unknown to its app server",
        handler: hold_unknown_work,
    },
    StepDefinition {
        pattern: "{string} holds work of the saved task {string}",
        handler: hold_saved_work,
    },
    StepDefinition {
        pattern: "the user deletes the task {string}",
        handler: delete_task,
    },
    StepDefinition {
        pattern: "the work of {string} goes from the runner",
        handler: check_work_goes,
    },
    StepDefinition {
        pattern: "the work of {string} stays on the runner",
        handler: check_work_stays,
    },
];
