use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;
use serde_json::{Value, json};

use crate::support::requirements::fleet_work::{
    CLAUDE_CODE_KIND, release_agent, wait_for_step_status,
};
use crate::support::requirements::runners_steps::captured;
use crate::support::requirements::workflow_agent_placing::pair_and_target;
use crate::support::requirements::workflows_world::WorkflowsWorld;

const RUNNER_NAME: &str = "build-box";
const FAILED_STATUS: &str = "failed";
const DONE_STATUS: &str = "done";

fn create_with_time_limit(
    world: &mut WorkflowsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let runs_on = pair_and_target(world, RUNNER_NAME)?;
    let step_label = captured(captures, 0)?;
    let mut agent = world.plan_agent(&step_label, CLAUDE_CODE_KIND, runs_on);
    let seconds = captures.numbers.first().ok_or("no time is given")?;
    agent.limits = json!({ "time_limit_seconds": seconds });
    let workflow_label = captured(captures, 1)?;
    world.create_signed_workflow(&workflow_label, vec![agent], Vec::new())
}

fn wait_for_status(
    world: &mut WorkflowsWorld,
    step_label: &str,
    status: &str,
) -> Result<Value, String> {
    let started = world.find_started_agent(step_label)?;
    let fleet = world.fleet()?;
    wait_for_step_status(fleet, &started.run_id, &started.agent.name, status)
}

fn keep_agent_working(
    world: &mut WorkflowsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    wait_for_status(world, &captured(captures, 0)?, FAILED_STATUS)?;
    Ok(())
}

fn let_agent_finish(
    world: &mut WorkflowsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let started = world.find_started_agent(&captured(captures, 0)?)?;
    release_agent(world.fleet()?, &started.agent.agent_key)
}

fn check_failure_reason(
    world: &mut WorkflowsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let run = wait_for_status(world, &captured(captures, 0)?, FAILED_STATUS)?;
    let reason = run["failure"]["reason"].as_str().unwrap_or_default();
    if !reason.contains(&captured(captures, 1)?) {
        return Err(format!("the step failed because {reason:?}"));
    }
    Ok(())
}

fn check_done(
    world: &mut WorkflowsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    wait_for_status(world, &captured(captures, 0)?, DONE_STATUS)?;
    Ok(())
}

pub const TIME_STEPS: &[StepDefinition<WorkflowsWorld>] = &[
    StepDefinition {
        pattern: "the step {string} of the workflow {string} may take {int} \
                  second",
        handler: create_with_time_limit,
    },
    StepDefinition {
        pattern: "the step {string} of the workflow {string} may take {int} \
                  seconds",
        handler: create_with_time_limit,
    },
    StepDefinition {
        pattern: "the agent of {string} does not finish in time",
        handler: keep_agent_working,
    },
    StepDefinition {
        pattern: "the agent of {string} finishes",
        handler: let_agent_finish,
    },
    StepDefinition {
        pattern: "{string} fails because of {string}",
        handler: check_failure_reason,
    },
    StepDefinition {
        pattern: "{string} is done",
        handler: check_done,
    },
];
