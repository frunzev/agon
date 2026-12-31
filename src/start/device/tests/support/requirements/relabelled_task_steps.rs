use agon_shared::ids::WorkspaceId;
use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;
use serde_json::json;
use uuid::Uuid;

use crate::support::error_description::describe;
use crate::support::json_text::read_text;
use crate::support::requirements::fleet_work::{
    TASK_DETAILS, create_workflow_task, wait_for_step_status,
};
use crate::support::requirements::fleet_workflows::start_created_task;
use crate::support::requirements::link_steps::require_name;
use crate::support::requirements::link_world::LinkWorld;
use crate::support::requirements::runners_steps::captured;
use crate::support::requirements::watched_runs::plan_watched_step;

const FAILED_STATUS: &str = "failed";
const FOREIGN_TASK: &str =
    "the sealed text cannot be opened with any workspace key";

#[derive(Debug)]
pub struct RelabelledTask {
    title: String,
    task_id: String,
    run_id: Option<String>,
}

fn save_task_in_workspace(
    world: &mut LinkWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let title = captured(captures, 0)?;
    world.workspace_name = Some(captured(captures, 1)?);
    let step = plan_watched_step();
    let task_id =
        create_workflow_task(world.fleet()?, &title, TASK_DETAILS, &[step])?;
    world.trust.relabelled_task = Some(RelabelledTask {
        title,
        task_id,
        run_id: None,
    });
    Ok(())
}

fn use_runner_in_both_workspaces(
    world: &mut LinkWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let runner_name = captured(captures, 0)?;
    require_name(&captured(captures, 1)?, &world.workspace_name())?;
    let fleet = world.fleet()?;
    fleet.pair_runner(&runner_name)?;
    let workspace = fleet.run(&json!({
        "command": "create_workspace",
        "name": captured(captures, 2)?,
    }))?;
    let workspace_id = read_text(&workspace, "/id")?;
    fleet.run(&json!({
        "command": "add_device_to_workspace",
        "workspace_id": workspace_id,
        "device_id": fleet.runner(&runner_name)?.device_id,
    }))?;
    let other_workspace = Uuid::parse_str(&workspace_id).map_err(describe)?;
    world.trust.other_workspace = Some(WorkspaceId(other_workspace));
    Ok(())
}

fn hand_out_for_other_workspace(
    world: &mut LinkWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let title = captured(captures, 0)?;
    let other_workspace = world.trust.other_workspace;
    let other_workspace = other_workspace.ok_or("no other workspace")?;
    let mut task = world.trust.relabelled_task.take().ok_or("no task")?;
    require_name(&title, &task.title)?;
    let fleet = world.fleet()?;
    fleet.server.rewrite_state(|state| {
        for project in state.projects.values_mut() {
            project.workspace_id = other_workspace;
        }
    })?;
    task.run_id = Some(start_created_task(fleet, &task.task_id)?);
    world.trust.relabelled_task = Some(task);
    Ok(())
}

fn check_task_refused(
    world: &mut LinkWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let runner_name = captured(captures, 0)?;
    let task = world.trust.relabelled_task.take().ok_or("no task")?;
    let run_id = task.run_id.ok_or("the task was not started")?;
    let step = plan_watched_step();
    let fleet = world.fleet()?;
    let run = wait_for_step_status(fleet, &run_id, &step.name, FAILED_STATUS)?;
    let reason = read_text(&run, "/failure/reason")?;
    if reason != FOREIGN_TASK {
        return Err(format!("{runner_name} failed the task: {reason}"));
    }
    if fleet.records_folder().join(&step.agent_key).exists() {
        return Err(format!("an agent of {runner_name} worked on the task"));
    }
    Ok(())
}

pub const RELABELLED_TASK_STEPS: &[StepDefinition<LinkWorld>] = &[
    StepDefinition {
        pattern: "the task {string} is saved in the workspace {string}",
        handler: save_task_in_workspace,
    },
    StepDefinition {
        pattern: "the runner {string} is in the workspaces {string} and \
                  {string}",
        handler: use_runner_in_both_workspaces,
    },
    StepDefinition {
        pattern: "the app server hands out {string} as a task of {string}",
        handler: hand_out_for_other_workspace,
    },
    StepDefinition {
        pattern: "{string} refuses the task and starts no agent",
        handler: check_task_refused,
    },
];
