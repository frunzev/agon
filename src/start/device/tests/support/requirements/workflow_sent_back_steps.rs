use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;
use serde_json::json;

use crate::support::requirements::asked_workflows::{
    create_asking_workflow, describe_question,
};
use crate::support::requirements::fleet_work::{
    CLAUDE_CODE_KIND, release_agent,
};
use crate::support::requirements::fleet_workflows::connect_agents;
use crate::support::requirements::runners_steps::captured;
use crate::support::requirements::workflow_agent_placing::{
    pair_and_target, wait_for_agent_on_runner,
};
use crate::support::requirements::workflow_commit_steps::{
    ROUND_LIMIT, SENT_BACK, finish_first_round, send_work_back,
    use_pushable_project, wait_for_second_round_end,
};
use crate::support::requirements::workflows_world::WorkflowsWorld;

fn lead_past_a_step(
    world: &mut WorkflowsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let first = describe_question(1, &captured(captures, 0)?);
    let passed = describe_question(2, &captured(captures, 2)?);
    let last = describe_question(3, &captured(captures, 3)?);
    let connections = [
        json!({
            "from": first["id"],
            "to": passed["id"],
            "condition": passed["name"],
        }),
        json!({
            "from": first["id"],
            "to": last["id"],
            "condition": last["name"],
        }),
        json!({ "from": passed["id"], "to": last["id"] }),
        json!({
            "from": last["id"],
            "to": passed["id"],
            "condition": SENT_BACK,
            "round_limit": ROUND_LIMIT,
        }),
    ];
    let workflow_label = captured(captures, 1)?;
    create_asking_workflow(
        world,
        &workflow_label,
        &[first, passed, last],
        &connections,
    )
}

fn check_at_the_same_time(
    world: &mut WorkflowsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let mut checkers = Vec::new();
    for position in [0, 2] {
        let label = captured(captures, position)?;
        let runs_on =
            pair_and_target(world, &captured(captures, position + 1)?)?;
        checkers.push(world.plan_agent(&label, CLAUDE_CODE_KIND, runs_on));
    }
    let writer_label = captured(captures, 4)?;
    let writer_place = pair_and_target(world, &captured(captures, 1)?)?;
    let writer =
        world.plan_agent(&writer_label, CLAUDE_CODE_KIND, writer_place);

    let mut connections = Vec::new();
    for checker in &checkers {
        connections.push(connect_agents(&writer, checker));
    }
    let mut sending_back = connect_agents(&checkers[0], &writer);
    sending_back["condition"] = json!(SENT_BACK);
    sending_back["round_limit"] = json!(ROUND_LIMIT);
    connections.push(sending_back);

    let mut agents = vec![writer];
    agents.extend(checkers);
    use_pushable_project(world)?;
    let workflow_label = captured(captures, 5)?;
    world.create_signed_workflow(&workflow_label, agents, connections)?;

    finish_first_round(world, &writer_label)?;
    for position in [0, 2] {
        let label = captured(captures, position)?;
        let runner_name = captured(captures, position + 1)?;
        wait_for_agent_on_runner(world, &label, &runner_name)?;
    }
    Ok(())
}

fn send_back_while_busy(
    world: &mut WorkflowsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    send_work_back(world, &captured(captures, 0)?)?;
    wait_for_second_round_end(world, &captured(captures, 1)?)
}

fn finish_old_check(
    world: &mut WorkflowsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let started = world.find_started_agent(&captured(captures, 0)?)?;
    release_agent(world.fleet()?, &started.agent.agent_key)
}

fn check_second_round(
    world: &mut WorkflowsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    wait_for_second_round_end(world, &captured(captures, 0)?)
}

pub const SENT_BACK_STEPS: &[StepDefinition<WorkflowsWorld>] = &[
    StepDefinition {
        pattern: "{string} of the workflow {string} leads to {string} or \
                  straight to {string}, which may send the work back",
        handler: lead_past_a_step,
    },
    StepDefinition {
        pattern: "{string} on {string} and {string} on {string} check what \
                  {string} made in the workflow {string}",
        handler: check_at_the_same_time,
    },
    StepDefinition {
        pattern: "{string} sends the work back and {string} makes it new \
                  while {string} still checks",
        handler: send_back_while_busy,
    },
    StepDefinition {
        pattern: "{string} ends its check of the old work",
        handler: finish_old_check,
    },
    StepDefinition {
        pattern: "{string} checks the new work too",
        handler: check_second_round,
    },
];
