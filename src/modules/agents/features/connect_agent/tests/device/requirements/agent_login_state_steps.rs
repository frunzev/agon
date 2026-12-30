use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;
use serde_json::{Value, json};

use crate::connect_agent::device::requirements::agent_subscription_steps::finish_login;
use crate::device::requirements::agent_choice_world::{
    AgentChoiceWorld, OWN_RUNNER_NAME,
};
use crate::support::requirements::agent_choice_names::find_agent_program;
use crate::support::requirements::agent_programs::{
    install_agent, log_agent_in,
};
use crate::support::requirements::fleet::Fleet;
use crate::support::requirements::fleet_work::CLAIM_LIMIT;
use crate::support::requirements::listed_runners::list_runners;
use crate::support::requirements::runners_steps::captured;
use crate::support::waiting::wait_for;

const LOGGED_IN_STATE: &str = "logged_in";
const NOT_LOGGED_IN_STATE: &str = "not_logged_in";
const NOT_INSTALLED_STATE: &str = "not_installed";
const THIS_COMPUTER: &str = "local_process";
const LOGIN_CODE_KEYS: &str = "login-code\r";

fn pair_with_agent(
    world: &mut AgentChoiceWorld,
    runner_name: &str,
    agent_label: &str,
    state: &'static str,
) -> Result<(), String> {
    let program = find_agent_program(agent_label)?.program;
    let fleet = world.fleet()?;
    fleet.pair_runner(runner_name)?;
    let home = fleet.runner(runner_name)?.home.path();
    if state != NOT_INSTALLED_STATE {
        install_agent(home, program)?;
    }
    if state == LOGGED_IN_STATE {
        log_agent_in(home, program)?;
    }
    world.expected_state = Some(state);
    Ok(())
}

fn pair_as_captured(
    world: &mut AgentChoiceWorld,
    captures: &StepCaptures,
    state: &'static str,
) -> Result<(), String> {
    let agent = captured(captures, 0)?;
    let runner = captured(captures, 1)?;
    pair_with_agent(world, &runner, &agent, state)
}

fn pair_logged_in(
    world: &mut AgentChoiceWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    pair_as_captured(world, captures, LOGGED_IN_STATE)
}

fn pair_not_logged_in(
    world: &mut AgentChoiceWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    pair_as_captured(world, captures, NOT_LOGGED_IN_STATE)
}

fn pair_not_installed(
    world: &mut AgentChoiceWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    pair_as_captured(world, captures, NOT_INSTALLED_STATE)
}

pub fn log_in_nowhere(
    world: &mut AgentChoiceWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let agent = captured(captures, 0)?;
    pair_with_agent(world, OWN_RUNNER_NAME, &agent, NOT_LOGGED_IN_STATE)?;
    report_again(world.fleet()?, OWN_RUNNER_NAME)?;
    wait_for_state(world, &agent, OWN_RUNNER_NAME, NOT_LOGGED_IN_STATE)
}

fn report_again(fleet: &mut Fleet, runner_name: &str) -> Result<(), String> {
    fleet.runner_mut(runner_name)?.kill();
    fleet.restart_machine(runner_name)
}

fn report_to_server(
    world: &mut AgentChoiceWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    report_again(world.fleet()?, &captured(captures, 0)?)
}

fn read_known_state(
    fleet: &Fleet,
    device_id: &str,
    kind: &str,
) -> Result<Option<Value>, String> {
    for entry in list_runners(fleet)? {
        let runner = &entry["runner"];
        if runner["device_id"] != device_id {
            continue;
        }
        let agents = runner["agents"].as_array().cloned();
        for agent in agents.unwrap_or_default() {
            if agent["agent"] == kind && agent["place"] == THIS_COMPUTER {
                return Ok(Some(agent["state"].clone()));
            }
        }
    }
    Ok(None)
}

fn wait_for_state(
    world: &mut AgentChoiceWorld,
    agent_label: &str,
    runner_name: &str,
    state: &str,
) -> Result<(), String> {
    let kind = find_agent_program(agent_label)?.kind;
    let fleet = world.fleet()?;
    let device_id = fleet.runner(runner_name)?.device_id.clone();
    let description = format!("{agent_label} to be known as {state}");
    wait_for(CLAIM_LIMIT, &description, || {
        let known = read_known_state(fleet, &device_id, kind)?;
        Ok((known == Some(json!(state))).then_some(()))
    })
}

fn check_known_as_added(
    world: &mut AgentChoiceWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let agent = captured(captures, 0)?;
    let runner = captured(captures, 1)?;
    wait_for_state(world, &agent, &runner, LOGGED_IN_STATE)
}

fn check_known_as_not_added(
    world: &mut AgentChoiceWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let agent = captured(captures, 0)?;
    let runner = captured(captures, 1)?;
    let expected = world.expected_state.ok_or("no agent state was set")?;
    if expected == LOGGED_IN_STATE {
        return Err(format!("{agent} was logged in on {runner}"));
    }
    wait_for_state(world, &agent, &runner, expected)
}

fn add_on_this_computer(
    world: &mut AgentChoiceWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let kind = find_agent_program(&captured(captures, 0)?)?.kind;
    let fleet = world.fleet()?;
    fleet.run_on_machine(
        OWN_RUNNER_NAME,
        &json!({
            "command": "start_agent_login",
            "agent": kind,
            "place": THIS_COMPUTER,
        }),
    )?;
    fleet.run_on_machine(
        OWN_RUNNER_NAME,
        &json!({ "command": "type_agent_login", "keys": LOGIN_CODE_KEYS }),
    )?;
    finish_login(fleet)
}

fn check_added_on_this_computer(
    world: &mut AgentChoiceWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let agent = captured(captures, 0)?;
    wait_for_state(world, &agent, OWN_RUNNER_NAME, LOGGED_IN_STATE)
}

pub const LOGIN_STATE_STEPS: &[StepDefinition<AgentChoiceWorld>] = &[
    StepDefinition {
        pattern: "{string} is logged in on {string}",
        handler: pair_logged_in,
    },
    StepDefinition {
        pattern: "{string} is not logged in on {string}",
        handler: pair_not_logged_in,
    },
    StepDefinition {
        pattern: "{string} is not installed on {string}",
        handler: pair_not_installed,
    },
    StepDefinition {
        pattern: "{string} is logged in nowhere",
        handler: log_in_nowhere,
    },
    StepDefinition {
        pattern: "{string} reports to the app server",
        handler: report_to_server,
    },
    StepDefinition {
        pattern: "the app server knows {string} as added on {string}",
        handler: check_known_as_added,
    },
    StepDefinition {
        pattern: "the app server knows {string} as not added on {string}",
        handler: check_known_as_not_added,
    },
    StepDefinition {
        pattern: "the user adds {string} on this computer and logs in",
        handler: add_on_this_computer,
    },
    StepDefinition {
        pattern: "{string} is listed as added on this computer",
        handler: check_added_on_this_computer,
    },
];
