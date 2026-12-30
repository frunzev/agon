use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;
use serde_json::json;

use crate::run_task::device::requirements::task_window_steps::place_path_in_repository;
use crate::support::requirements::agent_starts::read_agent_starts;
use crate::support::requirements::agon_edits::plan_task_change;
use crate::support::requirements::approvals_world::NEVER_ASKING_POLICY;
use crate::support::requirements::fleet_work::CLAIM_LIMIT;
use crate::support::requirements::runners_steps::captured;
use crate::support::requirements::task_agents::find_repository_folder;
use crate::support::requirements::task_window_world::TaskWindowWorld;
use crate::support::waiting::wait_for;

const WRITTEN_TEXT: &str = "the work of the agent";
const STARTS_AFTER_GOING_ON: usize = 2;

fn write_file_and_finish(
    world: &mut TaskWindowWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let title = captured(captures, 0)?;
    world.last_title = Some(title.clone());
    let policy = json!(NEVER_ASKING_POLICY);
    world.agents.save_task(&title, &policy)?;
    world.agents.start_agent(&title)?;

    let path = place_path_in_repository(world, &captured(captures, 1)?)?;
    let write = json!({
        "order": "write_file",
        "path": path,
        "text": WRITTEN_TEXT,
    });
    world.agents.order(&title, &write)?;
    world.agents.order(&title, &json!({ "order": "finish" }))?;
    world.agents.wait_for_run_status(&title, "done")?;
    Ok(())
}

fn rename_task(
    world: &mut TaskWindowWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let title = world.last_title()?;
    let new_title = captured(captures, 0)?;
    let fleet = world.agents.fleet()?;
    let renaming = plan_task_change(fleet, &title, "title", &new_title)?;
    fleet.run(&renaming)?;
    Ok(())
}

fn start_task_again(
    world: &mut TaskWindowWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let title = world.last_title()?;
    world.agents.queue_run(&title)
}

fn check_goes_on_with_file(
    world: &mut TaskWindowWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let path = captured(captures, 0)?;
    let key = world.agents.agent(&world.last_title()?)?.key;
    let records = world.agents.fleet()?.records_folder();
    let starts = wait_for(CLAIM_LIMIT, "the agent to go on", || {
        let starts = read_agent_starts(records, &key)?;
        let has_gone_on = starts.len() == STARTS_AFTER_GOING_ON;
        Ok(has_gone_on.then_some(starts))
    })?;

    for start in starts {
        let repository_folder = find_repository_folder(&start.folder)?;
        let file = start.folder.join(repository_folder).join(&path);
        if !file.exists() {
            let folder = start.folder.display();
            return Err(format!("the agent has no {path} in {folder}"));
        }
    }
    Ok(())
}

pub const RENAMED_TASK_STEPS: &[StepDefinition<TaskWindowWorld>] = &[
    StepDefinition {
        pattern: "the agent of {string} wrote the file {string} and finished",
        handler: write_file_and_finish,
    },
    StepDefinition {
        pattern: "the user renamed the task to {string}",
        handler: rename_task,
    },
    StepDefinition {
        pattern: "the user starts the task again",
        handler: start_task_again,
    },
    StepDefinition {
        pattern: "the agent goes on with the file {string}",
        handler: check_goes_on_with_file,
    },
];
