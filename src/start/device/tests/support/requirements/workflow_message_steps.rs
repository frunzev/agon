use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;
use serde_json::{Value, json};

use crate::support::requirements::agent_starts::read_agent_starts;
use crate::support::requirements::asked_workflows::{
    create_asking_workflow, describe_question, read_run, read_step,
};
use crate::support::requirements::conversing_agent::{
    install_conversing_agent, order_agent, read_heard,
};
use crate::support::requirements::fleet_pairing::RUNNER_ROLE;
use crate::support::requirements::fleet_work::{
    CLAIM_LIMIT, CLAUDE_CODE_KIND,
};
use crate::support::requirements::fleet_workflows::describe_agent;
use crate::support::requirements::runners_steps::{captured, captured_pair};
use crate::support::requirements::runners_world::convert_label_to_step_name;
use crate::support::requirements::task_agents::ASKING_POLICY;
use crate::support::requirements::workflows_world::WorkflowsWorld;
use crate::support::waiting::wait_for;

const RUNNER_NAME: &str = "office-pc";
const QUESTION_NUMBER: usize = 2;
const PERSON_AUTHOR: &str = "you";
const RESULT_QUESTION: &str = "OUTCOME: <name>, where <name> is one of: ";
const DONE_STATUS: &str = "done";
const FAILED_STATUS: &str = "failed";

pub fn pair_conversing_runner(
    world: &mut WorkflowsWorld,
    runner_name: &str,
) -> Result<(), String> {
    let fleet = world.fleet()?;
    let pending = fleet.start_joining(runner_name, RUNNER_ROLE)?;
    install_conversing_agent(pending.folders.home.path())?;
    let workspace_id = fleet.workspace_id.clone();
    fleet.approve_join(pending, &workspace_id)
}

fn start_deciding_agent(
    world: &mut WorkflowsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    pair_conversing_runner(world, RUNNER_NAME)?;
    let agent_label = captured(captures, 0)?;
    let runs_on = json!({ "kind": "any_free_runner" });
    let agent = world.plan_agent(&agent_label, CLAUDE_CODE_KIND, runs_on);
    let agent_key = agent.agent_key.clone();
    let deciding_step = describe_agent(0, &agent, ASKING_POLICY);
    world.placed_agents.push(agent);

    let question = describe_question(QUESTION_NUMBER, &captured(captures, 2)?);
    let connection = json!({
        "from": deciding_step["id"],
        "to": question["id"],
        "condition": captured(captures, 3)?,
    });
    let workflow_label = captured(captures, 1)?;
    let steps = [deciding_step, question];
    create_asking_workflow(world, &workflow_label, &steps, &[connection])?;
    world.start_run(&workflow_label)?;
    wait_for_newest_text(world, &agent_key)?;
    Ok(())
}

fn find_agent_key(
    world: &WorkflowsWorld,
    agent_label: &str,
) -> Result<String, String> {
    let agent_name = convert_label_to_step_name(agent_label);
    let mut agents = world.placed_agents.iter();
    let agent = agents.find(|agent| agent.name == agent_name);
    let agent = agent.ok_or_else(|| format!("{agent_label} never worked"))?;
    Ok(agent.agent_key.clone())
}

fn wait_for_newest_text(
    world: &mut WorkflowsWorld,
    agent_key: &str,
) -> Result<String, String> {
    let fleet = world.fleet()?;
    wait_for(CLAIM_LIMIT, "the agent to hear a text", || {
        let heard = read_heard(fleet, agent_key)?;
        if let Some(newest) = heard.last() {
            let newest_text = newest["message"].as_str().unwrap_or_default();
            return Ok(Some(newest_text.to_owned()));
        }
        let starts = read_agent_starts(fleet.records_folder(), agent_key)?;
        Ok(starts.first().map(|start| start.prompt.clone()))
    })
}

fn read_status_unless_failed(
    world: &mut WorkflowsWorld,
    captures: &StepCaptures,
) -> Result<Value, String> {
    let (agent_label, workflow_label) = captured_pair(captures)?;
    let run = read_run(world, &workflow_label)?;
    let status = read_step(&run, &agent_label)?["status"].clone();
    if status == FAILED_STATUS {
        let failure = &run["failure"];
        return Err(format!("{agent_label} failed because of {failure}"));
    }
    Ok(status)
}

fn write_in_chat(
    world: &mut WorkflowsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let text = captured(captures, 0)?;
    let run_id = world.start_run(&captured(captures, 1)?)?;
    let agent = world.placed_agents.last().ok_or("no agent works")?;
    let agent_key = agent.agent_key.clone();
    let fleet = world.fleet()?;
    fleet.run(&json!({
        "command": "send_chat_message",
        "workspace_id": fleet.workspace_id,
        "run_id": run_id,
        "text": text,
    }))?;
    wait_for(CLAIM_LIMIT, "the agent to hear the message", || {
        let newest_text = wait_for_newest_text(world, &agent_key)?;
        Ok(newest_text.starts_with(&text).then_some(()))
    })
}

fn end_turn_without_result(
    world: &mut WorkflowsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let agent_key = find_agent_key(world, &captured(captures, 0)?)?;
    let last_text = wait_for_newest_text(world, &agent_key)?;
    finish_turn(world, &agent_key)?;
    wait_for(CLAIM_LIMIT, "the agent to be asked again", || {
        read_status_unless_failed(world, captures)?;
        let newest_text = wait_for_newest_text(world, &agent_key)?;
        Ok((newest_text != last_text).then_some(()))
    })
}

fn finish_turn(
    world: &mut WorkflowsWorld,
    agent_key: &str,
) -> Result<(), String> {
    let records = world.fleet()?.records_folder();
    order_agent(records, agent_key, &json!({ "order": "finish" }))
}

fn read_asked_result(text: &str) -> Option<&str> {
    let (_words, choices) = text.split_once(RESULT_QUESTION)?;
    choices.trim().strip_suffix('.')
}

fn give_result_when_asked(
    world: &mut WorkflowsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let agent_key = find_agent_key(world, &captured(captures, 0)?)?;
    let newest_text = wait_for_newest_text(world, &agent_key)?;
    if let Some(result) = read_asked_result(&newest_text) {
        let result_line = format!("OUTCOME: {result}");
        let answer = json!({ "order": "say", "text": result_line });
        let records = world.fleet()?.records_folder();
        order_agent(records, &agent_key, &answer)?;
    }
    finish_turn(world, &agent_key)?;
    wait_for(CLAIM_LIMIT, "the agent to be done", || {
        let status = read_status_unless_failed(world, captures)?;
        Ok((status == DONE_STATUS).then_some(()))
    })
}

fn check_run_ends_well(
    world: &mut WorkflowsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let workflow_label = captured(captures, 0)?;
    wait_for(CLAIM_LIMIT, "the run to end well", || {
        let run = read_run(world, &workflow_label)?;
        Ok((run["status"] == DONE_STATUS).then_some(()))
    })
}

fn check_chat_shows_own_words(
    world: &mut WorkflowsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let run = read_run(world, &captured(captures, 0)?)?;
    let written_text = captured(captures, 1)?;
    let mut shown_texts = Vec::new();
    for message in run["chat"].as_array().into_iter().flatten() {
        if message["author"] == PERSON_AUTHOR {
            shown_texts.push(message["text"].clone());
        }
    }
    if shown_texts != [json!(written_text)] {
        return Err(format!("the chat shows {shown_texts:?}"));
    }
    Ok(())
}

pub const MESSAGE_STEPS: &[StepDefinition<WorkflowsWorld>] = &[
    StepDefinition {
        pattern: "{string} works in the workflow {string} and {string} \
                  follows its result {string}",
        handler: start_deciding_agent,
    },
    StepDefinition {
        pattern: "the user writes {string} in the chat of {string}",
        handler: write_in_chat,
    },
    StepDefinition {
        pattern: "{string} ends its turn in {string} without its result",
        handler: end_turn_without_result,
    },
    StepDefinition {
        pattern: "{string} gives its result in {string} when it is asked \
                  for it",
        handler: give_result_when_asked,
    },
    StepDefinition {
        pattern: "the run of {string} ends well",
        handler: check_run_ends_well,
    },
    StepDefinition {
        pattern: "the chat of {string} shows {string} as the user wrote it",
        handler: check_chat_shows_own_words,
    },
];
