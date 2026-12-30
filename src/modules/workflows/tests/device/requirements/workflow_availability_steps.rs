use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;

use crate::device::requirements::workflow_version_steps::read_saved_view;
use crate::support::requirements::fleet_workflows::{
    list_workflow_names, only_workspace, save_workflow,
};
use crate::support::requirements::runners_steps::captured;
use crate::support::requirements::runners_world::convert_label_to_step_name;
use crate::support::requirements::workflow_requests::{
    WorkflowRequest, plan_agents, request_workflow,
};
use crate::support::requirements::workflows_world::WorkflowsWorld;

const DEFAULT_STEP_LABEL: &str = "work";

fn add_two_workspaces(
    world: &mut WorkflowsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    world.start_fleet_in(&captured(captures, 0)?)?;
    world.add_workspace(&captured(captures, 1)?)
}

fn create_everywhere(
    world: &mut WorkflowsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let label = captured(captures, 0)?;
    let agents = plan_agents(world, &[DEFAULT_STEP_LABEL.to_owned()]);
    let request = WorkflowRequest {
        label: &label,
        workspace_label: None,
        agents: &agents,
        connections: Vec::new(),
    };
    request_workflow(world, request)?;
    Ok(())
}

fn create_limited(
    world: &mut WorkflowsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let label = captured(captures, 0)?;
    let workspace_label = captured(captures, 1)?;
    let agents = plan_agents(world, &[DEFAULT_STEP_LABEL.to_owned()]);
    let request = WorkflowRequest {
        label: &label,
        workspace_label: Some(&workspace_label),
        agents: &agents,
        connections: Vec::new(),
    };
    request_workflow(world, request)?;
    Ok(())
}

fn is_available(
    world: &mut WorkflowsWorld,
    label: &str,
    workspace_label: &str,
) -> Result<bool, String> {
    let workspace_id = world.workspace_id(workspace_label)?;
    let names = list_workflow_names(world.fleet()?, &workspace_id)?;
    Ok(names.contains(&convert_label_to_step_name(label)))
}

fn check_available(
    world: &mut WorkflowsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let label = captured(captures, 0)?;
    for workspace_label in captures.texts.iter().skip(1) {
        if !is_available(world, &label, workspace_label)? {
            return Err(format!("{label} is missing in {workspace_label}"));
        }
    }
    Ok(())
}

fn check_not_available(
    world: &mut WorkflowsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let label = captured(captures, 0)?;
    let workspace_label = captured(captures, 1)?;
    if is_available(world, &label, &workspace_label)? {
        return Err(format!("{label} is available in {workspace_label}"));
    }
    Ok(())
}

fn save_task_with_workflow(
    world: &mut WorkflowsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let workspace_id = world.workspace_id(&captured(captures, 0)?)?;
    if world.fleet()?.workspace_id != workspace_id {
        return Err("tasks are saved in the first workspace".to_owned());
    }
    world.save_task(&captured(captures, 1)?)?;
    Ok(())
}

fn limit_and_sign(
    world: &mut WorkflowsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let label = captured(captures, 0)?;
    let workspace_id = world.workspace_id(&captured(captures, 1)?)?;
    let mut workflow = read_saved_view(world, &label)?["workflow"].clone();
    workflow["availability"] = only_workspace(&workspace_id);
    save_workflow(world.fleet()?, &workspace_id, &workflow)?;
    world.sign_again(&label)
}

fn check_start_refused(
    world: &mut WorkflowsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let expected_refusal = captured(captures, 1)?;
    match world.start_run(&captured(captures, 0)?) {
        Err(refusal) if refusal.contains(&expected_refusal) => Ok(()),
        outcome => Err(format!("the start ended with {outcome:?}")),
    }
}

pub const AVAILABILITY_STEPS: &[StepDefinition<WorkflowsWorld>] = &[
    StepDefinition {
        pattern: "the user has the workspaces {string} and {string}",
        handler: add_two_workspaces,
    },
    StepDefinition {
        pattern: "the user creates the workflow {string}",
        handler: create_everywhere,
    },
    StepDefinition {
        pattern: "the user creates the workflow {string} limited to {string}",
        handler: create_limited,
    },
    StepDefinition {
        pattern: "the workflow {string} is available in {string} and {string}",
        handler: check_available,
    },
    StepDefinition {
        pattern: "the workflow {string} is available in {string}",
        handler: check_available,
    },
    StepDefinition {
        pattern: "the workflow {string} is not available in {string}",
        handler: check_not_available,
    },
    StepDefinition {
        pattern: "a task in {string} uses the workflow {string}",
        handler: save_task_with_workflow,
    },
    StepDefinition {
        pattern: "the user limits {string} to {string} and signs the change",
        handler: limit_and_sign,
    },
    StepDefinition {
        pattern: "the task with {string} does not start: {string}",
        handler: check_start_refused,
    },
];
