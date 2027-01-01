use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;
use serde_json::{Value, json};

use crate::choose_agent::device::requirements::agent_subscription_names::{
    NamedSubscription, read_name,
};
use crate::choose_agent::device::requirements::sandbox_place_steps::OUTSIDE_MARK;
use crate::connect_agent::device::requirements::agent_subscription_steps::{
    check_logins_again, list_reported_agents, read_number,
};
use crate::connect_agent::device::requirements::sandbox_login_steps::TOKEN_START;
use crate::device::requirements::agent_choice_world::{
    AgentChoiceWorld, CONTAINER_PLACE, OWN_RUNNER_NAME,
};
use crate::support::error_description::describe;
use crate::support::kept_credential::find_text_in_folder;
use crate::support::requirements::fleet_work::CLAIM_LIMIT;
use crate::support::requirements::runners_steps::captured;
use crate::support::waiting::wait_for;

const LOGGED_IN: &str = "logged_in";
const NOT_LOGGED_IN: &str = "not_logged_in";

fn find_state(
    agents: &[Value],
    named: &NamedSubscription,
    place: &str,
) -> Option<Value> {
    let found = agents.iter().find(|agent| {
        agent["agent"] == named.program.kind
            && read_number(agent) == named.number
            && agent["place"] == place
    });
    found.map(|agent| agent["state"].clone())
}

fn wait_for_sandbox_state(
    world: &mut AgentChoiceWorld,
    named: &NamedSubscription,
    state: &str,
) -> Result<(), String> {
    let shown = check_logins_again(world.fleet()?)?;
    let shown_agents = shown["container_logins"].as_array().cloned();
    let shown_agents = shown_agents.unwrap_or_default();
    if find_state(&shown_agents, named, CONTAINER_PLACE) != Some(json!(state))
    {
        return Err(format!("the computer shows {shown}"));
    }
    let description = format!("{} to be {state}", named.program.label);
    wait_for(CLAIM_LIMIT, &description, || {
        let reported = list_reported_agents(world.fleet()?)?;
        let known = find_state(&reported, named, CONTAINER_PLACE);
        Ok((known == Some(json!(state))).then_some(()))
    })
}

fn list_kept(
    world: &AgentChoiceWorld,
    account: &str,
) -> Result<usize, String> {
    let mut count = 0;
    for machine in world.engine()?.list_machines().map_err(describe)? {
        if find_text_in_folder(&machine.home, account)? {
            count += 1;
        }
    }
    Ok(count)
}

fn check_login_gone(
    world: &mut AgentChoiceWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let account = read_name(&captured(captures, 0)?)?.account();
    wait_for(CLAIM_LIMIT, "the login to be gone", || {
        Ok((list_kept(world, &account)? == 0).then_some(()))
    })
}

fn check_logged_in_there(
    world: &mut AgentChoiceWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let named = read_name(&captured(captures, 0)?)?;
    wait_for_sandbox_state(world, &named, LOGGED_IN)?;
    if list_kept(world, &named.account())? == 0 {
        return Err("the sandbox keeps no such login".to_owned());
    }
    Ok(())
}

fn check_nothing_ran_outside(
    world: &mut AgentChoiceWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    if world.fleet()?.records_folder().join(OUTSIDE_MARK).exists() {
        return Err("a program of an agent ran outside".to_owned());
    }
    Ok(())
}

fn check_nothing_kept_outside(
    world: &mut AgentChoiceWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let runner = world.fleet()?.runner(OWN_RUNNER_NAME)?;
    for folder in [runner.data.path(), runner.home.path()] {
        for text in ["-account-", TOKEN_START] {
            if find_text_in_folder(folder, text)? {
                return Err(format!("{} holds a login", folder.display()));
            }
        }
    }
    Ok(())
}

fn check_both_not_added(
    world: &mut AgentChoiceWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    for index in 0..2 {
        let named = read_name(&captured(captures, index)?)?;
        wait_for_sandbox_state(world, &named, NOT_LOGGED_IN)?;
        let reported = list_reported_agents(world.fleet()?)?;
        if find_state(&reported, &named, "local_process").is_some() {
            return Err(format!("{} is listed", named.program.label));
        }
    }
    Ok(())
}

fn check_still_logged_in(
    world: &mut AgentChoiceWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let named = read_name(&captured(captures, 0)?)?;
    wait_for_sandbox_state(world, &named, LOGGED_IN)
}

fn check_no_login_left(
    world: &mut AgentChoiceWorld,
    captures: &StepCaptures,
    table: &DataTable,
) -> Result<(), String> {
    check_login_gone(world, captures, table)?;
    let named = read_name(&captured(captures, 0)?)?;
    let status = check_logins_again(world.fleet()?)?;
    let shown = status["container_logins"].as_array().cloned();
    let shown = shown.unwrap_or_default();
    if find_state(&shown, &named, CONTAINER_PLACE) == Some(json!(LOGGED_IN)) {
        return Err(format!("the computer shows {status}"));
    }
    Ok(())
}

pub const SANDBOX_KEEPING_STEPS: &[StepDefinition<AgentChoiceWorld>] = &[
    StepDefinition {
        pattern: "{string} is logged in inside the sandbox of {string}",
        handler: check_logged_in_there,
    },
    StepDefinition {
        pattern: "no program of an agent ran on {string} itself",
        handler: check_nothing_ran_outside,
    },
    StepDefinition {
        pattern: "{string} itself keeps nothing of the login",
        handler: check_nothing_kept_outside,
    },
    StepDefinition {
        pattern: "{string} and {string} are not added on {string}",
        handler: check_both_not_added,
    },
    StepDefinition {
        pattern: "nothing of the login of {string} is left",
        handler: check_no_login_left,
    },
    StepDefinition {
        pattern: "{string} is still logged in inside the sandbox",
        handler: check_still_logged_in,
    },
];
