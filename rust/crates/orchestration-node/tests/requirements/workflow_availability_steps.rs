use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;

use crate::fleet_workflows::list_workflow_names;
use crate::runners_steps::captured;
use crate::runners_world::convert_label_to_step_name;
use crate::workflow_requests::{
    WorkflowRequest, plan_agents, request_workflow,
};
use crate::workflows_world::WorkflowsWorld;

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
];
