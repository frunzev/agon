use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;
use serde_json::{Value, json};

use crate::choose_agent::device::requirements::agent_subscription_names::read_name;
use crate::connect_agent::device::requirements::agent_subscription_steps::{
    check_logins_again, list_reported_agents, log_in, read_number,
    start_login, wait_for_logged_in,
};
use crate::device::requirements::agent_choice_world::{
    AgentChoiceWorld, OWN_RUNNER_NAME,
};
use crate::support::requirements::fleet::Fleet;
use crate::support::requirements::runners_steps::captured;

fn log_one_in(
    world: &mut AgentChoiceWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let added = read_name(&captured(captures, 0)?)?;
    let fleet = world.fleet()?;
    fleet.pair_runner(OWN_RUNNER_NAME)?;
    log_in(fleet, &added)?;
    wait_for_logged_in(fleet, added.program.kind, &[added.number])
}

fn cancel_login(
    world: &mut AgentChoiceWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let cancelled = read_name(&captured(captures, 0)?)?;
    let fleet = world.fleet()?;
    start_login(fleet, &cancelled)?;
    let stop = json!({ "command": "stop_agent_login" });
    fleet.run_on_machine(OWN_RUNNER_NAME, &stop)?;
    Ok(())
}

fn list_agents_everywhere(fleet: &mut Fleet) -> Result<Vec<Value>, String> {
    let status = check_logins_again(fleet)?;
    let mut listed = list_reported_agents(fleet)?;
    let extra_logins = status["extra_logins"].as_array().cloned();
    listed.extend(extra_logins.unwrap_or_default());
    Ok(listed)
}

fn check_not_listed(
    world: &mut AgentChoiceWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let listed = list_agents_everywhere(world.fleet()?)?;
    let cancelled = read_name(&captured(captures, 0)?)?;

    for agent in listed {
        let is_cancelled = agent["agent"] == cancelled.program.kind
            && read_number(&agent) == cancelled.number;
        if is_cancelled {
            return Err(format!("still listed: {agent}"));
        }
    }
    Ok(())
}

pub const CANCELLED_LOGIN_STEPS: &[StepDefinition<AgentChoiceWorld>] = &[
    StepDefinition {
        pattern: "{string} is added on this computer",
        handler: log_one_in,
    },
    StepDefinition {
        pattern: "the user starts to add {string} and cancels the login",
        handler: cancel_login,
    },
    StepDefinition {
        pattern: "{string} is not listed",
        handler: check_not_listed,
    },
];
