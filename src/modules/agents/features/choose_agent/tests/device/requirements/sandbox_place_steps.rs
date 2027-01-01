use std::fs;

use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;
use serde_json::{Value, json};

use crate::device::requirements::agent_choice_world::{
    AgentChoiceWorld, OWN_RUNNER_NAME,
};
use crate::support::error_description::describe;
use crate::support::requirements::agent_starts::read_agent_starts;
use crate::support::requirements::fleet_work::CLAIM_LIMIT;
use crate::support::requirements::listed_runners::{
    is_runner_online, list_runners,
};
use crate::support::requirements::runner_process::StartingPlace;
use crate::support::requirements::runners_steps::captured;
use crate::support::requirements::task_place_steps::{
    SANDBOX_LABEL, read_place, wait_for_only_offer,
};
use crate::support::waiting::wait_for;

const PLACE_FILE_NAME: &str = "agent-place.json";
const BROKEN_PROGRAM: &str = "#!/bin/sh\nexit 1\n";
const SANDBOX_PROBLEM: &str = "The sandbox of the agents does not work";
const SANDBOX_REFUSAL: &str = "the sandbox stays on";
const FOLDER_IN_SANDBOX: &str = "/home/agent/workspace";
pub const OUTSIDE_MARK: &str = "ran-outside-the-sandbox";

fn never_choose_place(
    world: &mut AgentChoiceWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let runner_name = captured(captures, 0)?;
    world.pair_with_sandbox(&runner_name, StartingPlace::NeverChosen)
}

fn choose_in_older_app(
    world: &mut AgentChoiceWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let runner_name = captured(captures, 0)?;
    let place = read_place(&captured(captures, 1)?)?;
    world.pair_with_sandbox(&runner_name, StartingPlace::NeverChosen)?;
    let fleet = world.fleet()?;
    fleet.runner_mut(&runner_name)?.kill();
    let data_folder = fleet.runner_data_folder(&runner_name)?;
    let older_choice = json!([place]).to_string();
    fs::write(data_folder.join(PLACE_FILE_NAME), older_choice)
        .map_err(describe)?;
    fleet.restart_machine(&runner_name)
}

fn break_the_sandbox(
    world: &mut AgentChoiceWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let runner_name = captured(captures, 0)?;
    let script = BROKEN_PROGRAM.to_owned();
    world.pair_with_engine(&runner_name, StartingPlace::NeverChosen, script)
}

fn read_problem(
    world: &mut AgentChoiceWorld,
    runner_name: &str,
) -> Result<Value, String> {
    let status = json!({ "command": "status" });
    let shown = world.fleet()?.run_on_machine(runner_name, &status)?;
    Ok(shown["runner_problem"].clone())
}

fn wait_until_ready(
    world: &mut AgentChoiceWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let runner_name = captured(captures, 0)?;
    let device_id = world.fleet()?.runner(&runner_name)?.device_id.clone();
    wait_for(CLAIM_LIMIT, "the computer to get ready", || {
        let has_problem = read_problem(world, &runner_name)?.is_string();
        let is_online = is_runner_online(world.fleet()?, &device_id)?;
        Ok((has_problem || is_online).then_some(()))
    })
}

fn check_only_place(
    world: &mut AgentChoiceWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let runner_name = captured(captures, 0)?;
    let place = read_place(&captured(captures, 1)?)?;
    world.pair_with_sandbox(&runner_name, StartingPlace::Container)?;
    let fleet = world.fleet()?;
    let device_id = fleet.runner(&runner_name)?.device_id.clone();
    wait_for_only_offer(fleet, &device_id, place)
}

fn ask_without_clear_yes(
    world: &mut AgentChoiceWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let runner_name = captured(captures, 0)?;
    let place = read_place(&captured(captures, 1)?)?;
    let choice =
        json!({ "command": "choose_agent_offers", "offers": [place] });
    let answer = world.fleet()?.run_on_machine(&runner_name, &choice);
    world.refusal = answer.err();
    Ok(())
}

fn check_sandbox_stays(
    world: &mut AgentChoiceWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let refusal = world.refusal.as_deref().unwrap_or_default();
    if refusal.contains(SANDBOX_REFUSAL) {
        return Ok(());
    }
    Err(format!("the app answered {refusal:?}"))
}

fn check_no_place(
    world: &mut AgentChoiceWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let runner_name = captured(captures, 0)?;
    let fleet = world.fleet()?;
    let device_id = fleet.runner(&runner_name)?.device_id.clone();
    for entry in list_runners(fleet)? {
        let runner = &entry["runner"];
        let offers = runner["offers"].as_array().cloned();
        let has_offer = offers.is_some_and(|offers| !offers.is_empty());
        if runner["device_id"] == device_id.as_str() && has_offer {
            return Err(format!("agents can work there: {runner}"));
        }
    }
    Ok(())
}

fn check_problem_told(
    world: &mut AgentChoiceWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let problem = read_problem(world, &captured(captures, 0)?)?;
    let is_told = problem
        .as_str()
        .is_some_and(|problem| problem.contains(SANDBOX_PROBLEM));
    if is_told {
        return Ok(());
    }
    Err(format!("the computer says {problem}"))
}

fn start_task_elsewhere(
    world: &mut AgentChoiceWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    world.fleet()?.agent_place = read_place(&captured(captures, 0)?)?;
    world.doer = Some(json!({ "kind": "one_agent", "agent": "claude_code" }));
    world.plan_agent_key();
    world.start_task_on_paired_runner()
}

pub fn check_agent_place(
    world: &mut AgentChoiceWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let expected_place = captured(captures, 0)?;
    if expected_place != SANDBOX_LABEL {
        return Err(format!("no agent is expected {expected_place}"));
    }
    let agent_key = world.agent_key.clone().ok_or("no task was started")?;
    let records = world.fleet()?.records_folder();
    let start = wait_for(CLAIM_LIMIT, "the agent to start", || {
        Ok(read_agent_starts(records, &agent_key)?.pop())
    })?;
    let worked_outside = records.join(OUTSIDE_MARK).exists();
    if worked_outside || !start.folder.starts_with(FOLDER_IN_SANDBOX) {
        return Err(format!("the agent works in {:?}", start.folder));
    }
    Ok(())
}

pub fn turn_sandbox_on(
    world: &mut AgentChoiceWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let runner_name = captured(captures, 0)?;
    world.pair_with_sandbox(&runner_name, StartingPlace::Container)?;
    if runner_name != OWN_RUNNER_NAME {
        return Err(format!("{runner_name} is not this computer"));
    }
    Ok(())
}

pub const SANDBOX_PLACE_STEPS: &[StepDefinition<AgentChoiceWorld>] = &[
    StepDefinition {
        pattern: "the user never chose where agents work on {string}",
        handler: never_choose_place,
    },
    StepDefinition {
        pattern: "an older app let agents on {string} work {string}",
        handler: choose_in_older_app,
    },
    StepDefinition {
        pattern: "the sandbox does not work on {string}",
        handler: break_the_sandbox,
    },
    StepDefinition {
        pattern: "{string} gets ready to run agents",
        handler: wait_until_ready,
    },
    StepDefinition {
        pattern: "{string} lets agents work only {string}",
        handler: check_only_place,
    },
    StepDefinition {
        pattern: "{string} is asked to run agents {string} without a clear \
                  yes",
        handler: ask_without_clear_yes,
    },
    StepDefinition {
        pattern: "the app refuses it because the sandbox stays on",
        handler: check_sandbox_stays,
    },
    StepDefinition {
        pattern: "no agent can work on {string}",
        handler: check_no_place,
    },
    StepDefinition {
        pattern: "{string} says that the sandbox does not work",
        handler: check_problem_told,
    },
    StepDefinition {
        pattern: "it gets a task that asks for {string}",
        handler: start_task_elsewhere,
    },
    StepDefinition {
        pattern: "the agent of the task works {string}",
        handler: check_agent_place,
    },
    StepDefinition {
        pattern: "agents on {string} work only in the sandbox",
        handler: turn_sandbox_on,
    },
];
