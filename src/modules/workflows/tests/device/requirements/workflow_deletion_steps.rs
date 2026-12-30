use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;
use serde_json::json;

use crate::device::requirements::workflow_version_steps::read_saved_view;
use crate::support::json_text::read_text;
use crate::support::requirements::fleet_work::TASK_DETAILS;
use crate::support::requirements::fleet_workflows::{
    describe_task_with_workflow, list_workflow_names,
};
use crate::support::requirements::jobs_world::describe_daily_schedule;
use crate::support::requirements::refusals::check_refusal_words;
use crate::support::requirements::runners_steps::captured;
use crate::support::requirements::runners_world::convert_label_to_step_name;
use crate::support::requirements::workflows_world::WorkflowsWorld;

const NIGHT_HOUR: u32 = 2;

fn read_workflow_id(
    world: &mut WorkflowsWorld,
    label: &str,
) -> Result<String, String> {
    let view = read_saved_view(world, label)?;
    read_text(&view, "/workflow/id")
}

fn is_saved(world: &mut WorkflowsWorld, label: &str) -> Result<bool, String> {
    let fleet = world.fleet()?;
    let names = list_workflow_names(fleet, &fleet.workspace_id)?;
    Ok(names.contains(&convert_label_to_step_name(label)))
}

fn save_nightly_job(
    world: &mut WorkflowsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let label = captured(captures, 0)?;
    let workflow_id = read_workflow_id(world, &label)?;
    let fleet = world.fleet()?;
    let task =
        describe_task_with_workflow(fleet, &label, TASK_DETAILS, &workflow_id);
    fleet.run(&json!({
        "command": "create_job",
        "task": task,
        "schedule": describe_daily_schedule(NIGHT_HOUR, 0),
    }))?;
    Ok(())
}

fn try_to_delete(
    world: &mut WorkflowsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let workflow_id = read_workflow_id(world, &captured(captures, 0)?)?;
    let deletion = world.fleet()?.run(&json!({
        "command": "delete_workflow",
        "workflow_id": workflow_id,
    }));
    world.deletion_refusal = deletion.err();
    Ok(())
}

fn check_deletion_refused(
    world: &mut WorkflowsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    check_refusal_words(world.deletion_refusal.as_deref(), captures)
}

fn check_gone(
    world: &mut WorkflowsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let label = captured(captures, 0)?;
    if is_saved(world, &label)? {
        let refusal = &world.deletion_refusal;
        return Err(format!("{label} is still there: {refusal:?}"));
    }
    Ok(())
}

fn check_still_there(
    world: &mut WorkflowsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let label = captured(captures, 0)?;
    if !is_saved(world, &label)? {
        return Err(format!("{label} was deleted"));
    }
    Ok(())
}

pub const DELETION_STEPS: &[StepDefinition<WorkflowsWorld>] = &[
    StepDefinition {
        pattern: "a job runs the workflow {string} every night",
        handler: save_nightly_job,
    },
    StepDefinition {
        pattern: "the user deletes the workflow {string}",
        handler: try_to_delete,
    },
    StepDefinition {
        pattern: "the deletion is refused with {string}",
        handler: check_deletion_refused,
    },
    StepDefinition {
        pattern: "the workflow {string} is gone",
        handler: check_gone,
    },
    StepDefinition {
        pattern: "the workflow {string} is still there",
        handler: check_still_there,
    },
];
