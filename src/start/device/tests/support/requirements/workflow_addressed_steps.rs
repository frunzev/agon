use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;
use serde_json::{Value, json};

use crate::support::requirements::asked_workflows::read_step;
use crate::support::requirements::conversing_agent::{
    order_agent, read_heard,
};
use crate::support::requirements::fleet_work::{
    CLAIM_LIMIT, CLAUDE_CODE_KIND, show_run,
};
use crate::support::requirements::runners_steps::captured;
use crate::support::requirements::task_agents::ASKING_POLICY;
use crate::support::requirements::workflow_agent_placing::{
    specific_runner, wait_for_agent_on_runner,
};
use crate::support::requirements::workflow_message_steps::pair_conversing_runner;
use crate::support::requirements::workflows_world::WorkflowsWorld;
use crate::support::waiting::wait_for;

const QUESTION: &str = "Which login?";

fn name_runner_of(agent_label: &str) -> String {
    format!("{agent_label}-pc")
}

fn start_two_agents(
    world: &mut WorkflowsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    world.fleet()?.approval_policy = ASKING_POLICY;
    let agent_labels = [captured(captures, 0)?, captured(captures, 1)?];
    let mut agents = Vec::new();
    for agent_label in &agent_labels {
        let runner_name = name_runner_of(agent_label);
        pair_conversing_runner(world, &runner_name)?;
        let runner = world.fleet()?.runner(&runner_name)?;
        let runs_on = specific_runner(&runner.device_id);
        agents.push(world.plan_agent(agent_label, CLAUDE_CODE_KIND, runs_on));
    }
    let workflow_label = captured(captures, 2)?;
    world.create_signed_workflow(&workflow_label, agents, Vec::new())?;

    world.start_run(&workflow_label)?;
    for agent_label in &agent_labels {
        let runner_name = name_runner_of(agent_label);
        wait_for_agent_on_runner(world, agent_label, &runner_name)?;
    }
    Ok(())
}

fn ask_from_both(
    world: &mut WorkflowsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    for position in [0, 1] {
        let agent_label = captured(captures, position)?;
        let started = world.find_started_agent(&agent_label)?;
        let fleet = world.fleet()?;
        let ask = json!({
            "order": "ask_question",
            "question": QUESTION,
            "choices": ["OAuth", "Passwords"],
        });
        let agent_key = &started.agent.agent_key;
        order_agent(fleet.records_folder(), agent_key, &ask)?;
        wait_for(CLAIM_LIMIT, "the question of the agent", || {
            let run = show_run(fleet, &started.run_id)?;
            let question = &read_step(&run, &agent_label)?["question"];
            Ok((!question.is_null()).then_some(()))
        })?;
    }
    Ok(())
}

fn answer_both(
    world: &mut WorkflowsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    for position in [0, 2] {
        let agent_label = captured(captures, position)?;
        let answer = captured(captures, position + 1)?;
        let started = world.find_started_agent(&agent_label)?;
        world.fleet()?.run(&json!({
            "command": "answer_person_step",
            "run_id": started.run_id,
            "step_name": started.agent.name,
            "answer": &answer,
        }))?;
        wait_until_heard(world, &agent_label, &json!({ "answer": answer }))?;
    }
    Ok(())
}

fn write_to_both(
    world: &mut WorkflowsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    for position in [0, 2] {
        let text = captured(captures, position)?;
        let agent_label = captured(captures, position + 1)?;
        let started = world.find_started_agent(&agent_label)?;
        let fleet = world.fleet()?;
        fleet.run(&json!({
            "command": "send_chat_message",
            "workspace_id": fleet.workspace_id,
            "run_id": started.run_id,
            "text": &text,
            "for_step": started.agent.name,
        }))?;
        wait_until_heard(world, &agent_label, &json!({ "message": text }))?;
    }
    Ok(())
}

fn read_heard_by(
    world: &mut WorkflowsWorld,
    agent_label: &str,
) -> Result<Vec<Value>, String> {
    let started = world.find_started_agent(agent_label)?;
    read_heard(world.fleet()?, &started.agent.agent_key)
}

fn wait_until_heard(
    world: &mut WorkflowsWorld,
    agent_label: &str,
    expected: &Value,
) -> Result<(), String> {
    let description = format!("{agent_label} to hear {expected}");
    wait_for(CLAIM_LIMIT, &description, || {
        let heard = read_heard_by(world, agent_label)?;
        Ok(heard.contains(expected).then_some(()))
    })
}

fn check_hears_only(
    world: &mut WorkflowsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let agent_label = captured(captures, 0)?;
    let text = json!(captured(captures, 1)?);
    let heard = read_heard_by(world, &agent_label)?;
    let [only] = heard.as_slice() else {
        return Err(format!("{agent_label} heard {heard:?}"));
    };
    if only["answer"] != text && only["message"] != text {
        return Err(format!("{agent_label} heard {only}"));
    }
    Ok(())
}

pub const ADDRESSED_STEPS: &[StepDefinition<WorkflowsWorld>] = &[
    StepDefinition {
        pattern: "{string} and {string} work at the same time in the \
                  workflow {string}",
        handler: start_two_agents,
    },
    StepDefinition {
        pattern: "{string} and {string} each ask the user a question",
        handler: ask_from_both,
    },
    StepDefinition {
        pattern: "the user answers {string} with {string} and {string} \
                  with {string}",
        handler: answer_both,
    },
    StepDefinition {
        pattern: "the user writes {string} to {string} and {string} to \
                  {string}",
        handler: write_to_both,
    },
    StepDefinition {
        pattern: "{string} hears only {string}",
        handler: check_hears_only,
    },
];
