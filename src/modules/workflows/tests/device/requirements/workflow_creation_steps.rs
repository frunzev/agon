use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;

use crate::support::requirements::fleet_work::CLAUDE_CODE_KIND;
use crate::support::requirements::fleet_workflows::{
    connect_agents, connect_in_order, read_saved_step_links,
    read_saved_step_names,
};
use crate::support::requirements::runners_steps::captured;
use crate::support::requirements::runners_world::convert_label_to_step_name;
use crate::support::requirements::workflow_requests::{
    WorkflowRequest, any_free_runner, plan_agents, read_table_rows,
    request_workflow,
};
use crate::support::requirements::workflows_world::WorkflowsWorld;

const STEP_COLUMN: &str = "step";
const LOOPING_WORKFLOW_LABEL: &str = "looping";

fn create_with_steps(
    world: &mut WorkflowsWorld,
    captures: &StepCaptures,
    table: &DataTable,
) -> Result<(), String> {
    let label = captured(captures, 0)?;
    let mut step_labels = Vec::new();
    for row in read_table_rows(table, &[STEP_COLUMN])? {
        let step_label = row.first().ok_or("a step row is empty")?;
        step_labels.push(step_label.clone());
    }
    let agents = plan_agents(world, &step_labels);
    let connections = connect_in_order(&agents);
    let request = WorkflowRequest {
        label: &label,
        workspace_label: None,
        agents: &agents,
        connections,
    };
    request_workflow(world, request)?;
    let step_names = agents.into_iter().map(|agent| agent.name).collect();
    world.requested_steps.insert(label, step_names);
    Ok(())
}

fn check_steps_in_order(
    world: &mut WorkflowsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let label = captured(captures, 0)?;
    let requested = world.requested_steps.get(&label).cloned();
    let requested =
        requested.ok_or_else(|| format!("{label} was never requested"))?;
    let fleet = world.fleet()?;
    let workspace_id = fleet.workspace_id.clone();
    let name = convert_label_to_step_name(&label);
    let saved = read_saved_step_names(fleet, &workspace_id, &name)?;
    if saved != requested {
        return Err(format!("{label} is saved with the steps {saved:?}"));
    }
    let links = read_saved_step_links(fleet, &workspace_id, &name)?;
    let mut requested_links = Vec::new();
    for pair in requested.windows(2) {
        requested_links.push((pair[0].clone(), pair[1].clone()));
    }
    if links != requested_links {
        return Err(format!("{label} is saved with the links {links:?}"));
    }
    Ok(())
}

fn create_loop(
    world: &mut WorkflowsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let later_label = captured(captures, 0)?;
    let earlier_label = captured(captures, 1)?;
    let earlier =
        world.plan_agent(&earlier_label, CLAUDE_CODE_KIND, any_free_runner());
    let later =
        world.plan_agent(&later_label, CLAUDE_CODE_KIND, any_free_runner());
    let connections = vec![
        connect_agents(&earlier, &later),
        connect_agents(&later, &earlier),
    ];
    let agents = [earlier, later];
    let request = WorkflowRequest {
        label: LOOPING_WORKFLOW_LABEL,
        workspace_label: None,
        agents: &agents,
        connections,
    };
    world.creation_refusal = request_workflow(world, request).err();
    Ok(())
}

fn check_refused(
    world: &mut WorkflowsWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    if world.creation_refusal.is_none() {
        return Err("the workflow was saved".into());
    }
    Ok(())
}

fn check_nothing_saved(
    world: &mut WorkflowsWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let stored = world.fleet()?.server.read_stored_state()?;
    if !stored.workflows.is_empty() {
        let count = stored.workflows.len();
        return Err(format!("the app server holds {count} workflows"));
    }
    Ok(())
}

pub const CREATION_STEPS: &[StepDefinition<WorkflowsWorld>] = &[
    StepDefinition {
        pattern: "the user creates the workflow {string} with the steps:",
        handler: create_with_steps,
    },
    StepDefinition {
        pattern: "the workflow {string} is saved with the steps in that order",
        handler: check_steps_in_order,
    },
    StepDefinition {
        pattern: "the user creates a workflow where {string} leads back to \
                  {string} without a limit",
        handler: create_loop,
    },
    StepDefinition {
        pattern: "the workflow is refused",
        handler: check_refused,
    },
    StepDefinition {
        pattern: "no workflow is saved",
        handler: check_nothing_saved,
    },
];
