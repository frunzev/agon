use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;

use crate::support::requirements::fleet_work::{
    CLAUDE_CODE_KIND, ask_agent_to_report, release_agent, wait_for_step_status,
};
use crate::support::requirements::fleet_workflows::{
    WorkflowAgentPlan, connect_agents,
};
use crate::support::requirements::runners_steps::{captured, captured_pair};
use crate::support::requirements::runners_world::convert_label_to_step_name;
use crate::support::requirements::workflow_agent_placing::{
    pair_and_target, wait_for_agent_on_runner,
};
use crate::support::requirements::workflows_world::WorkflowsWorld;

const RUNNING_STATUS: &str = "running";
const DONE_STATUS: &str = "done";

fn place_two_agents(
    world: &mut WorkflowsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    for pair_position in [0, 2] {
        let agent_label = captured(captures, pair_position)?;
        let runner_name = captured(captures, pair_position + 1)?;
        let runs_on = pair_and_target(world, &runner_name)?;
        let agent = world.plan_agent(&agent_label, CLAUDE_CODE_KIND, runs_on);
        world.placed_agents.push(agent);
    }
    Ok(())
}

pub fn take_placed_agent(
    world: &mut WorkflowsWorld,
    agent_label: &str,
) -> Result<WorkflowAgentPlan, String> {
    let agent_name = convert_label_to_step_name(agent_label);
    let position = world
        .placed_agents
        .iter()
        .position(|agent| agent.name == agent_name);
    let position =
        position.ok_or_else(|| format!("{agent_label} was never placed"))?;
    Ok(world.placed_agents.remove(position))
}

fn create_in_sequence(
    world: &mut WorkflowsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let later = take_placed_agent(world, &captured(captures, 0)?)?;
    let earlier = take_placed_agent(world, &captured(captures, 1)?)?;
    let workflow_label = captured(captures, 2)?;
    let connections = vec![connect_agents(&earlier, &later)];
    let agents = vec![earlier, later];
    world.create_signed_workflow(&workflow_label, agents, connections)
}

fn finish_with_plan(
    world: &mut WorkflowsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let agent_label = captured(captures, 0)?;
    let plan_text = captured(captures, 1)?;
    let started = world.start_run_of_agent(&agent_label)?;
    let fleet = world.fleet()?;
    let step_name = &started.agent.name;
    let agent_key = &started.agent.agent_key;
    wait_for_step_status(fleet, &started.run_id, step_name, RUNNING_STATUS)?;
    ask_agent_to_report(fleet, agent_key, &plan_text)?;
    release_agent(fleet, agent_key)?;
    wait_for_step_status(fleet, &started.run_id, step_name, DONE_STATUS)?;
    Ok(())
}

fn check_starts_with_plan(
    world: &mut WorkflowsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let (agent_label, runner_name) = captured_pair(captures)?;
    let plan_text = captured(captures, 2)?;
    let start = wait_for_agent_on_runner(world, &agent_label, &runner_name)?;
    if !start.prompt.contains(&plan_text) {
        return Err(format!("{agent_label} started without {plan_text:?}"));
    }
    Ok(())
}

pub const RESULT_STEPS: &[StepDefinition<WorkflowsWorld>] = &[
    StepDefinition {
        pattern: "{string} runs on {string} and {string} on {string}",
        handler: place_two_agents,
    },
    StepDefinition {
        pattern: "{string} comes after {string} in the workflow {string}",
        handler: create_in_sequence,
    },
    StepDefinition {
        pattern: "{string} finishes with the plan {string}",
        handler: finish_with_plan,
    },
    StepDefinition {
        pattern: "{string} starts on {string} with the plan {string}",
        handler: check_starts_with_plan,
    },
];
