use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;
use serde_json::{Value, json};

use crate::choose_agent::device::requirements::agent_subscription_names::{
    NamedSubscription, read_name,
};
use crate::connect_agent::device::requirements::agent_login_state_steps::log_in_nowhere;
use crate::device::requirements::agent_choice_world::{
    AgentChoiceWorld, OWN_RUNNER_NAME,
};
use crate::support::requirements::fleet::Fleet;
use crate::support::requirements::fleet_work::CLAIM_LIMIT;
use crate::support::requirements::listed_runners::list_runners;
use crate::support::requirements::runners_steps::captured;
use crate::support::waiting::wait_for;

const THIS_COMPUTER: &str = "local_process";
const LOGGED_IN_STATE: &str = "logged_in";
const FINISHED_LOGIN: &str = "finished";

pub fn log_in(
    fleet: &mut Fleet,
    named: &NamedSubscription,
) -> Result<(), String> {
    start_login(fleet, named)?;
    let typed_code = json!({
        "command": "type_agent_login",
        "keys": format!("{}\r", named.account()),
    });
    fleet.run_on_machine(OWN_RUNNER_NAME, &typed_code)?;
    finish_login(fleet)
}

pub fn finish_login(fleet: &mut Fleet) -> Result<(), String> {
    wait_for(CLAIM_LIMIT, "the login to finish", || {
        let shown = fleet.run_on_machine(
            OWN_RUNNER_NAME,
            &json!({ "command": "read_agent_login" }),
        )?;
        Ok((shown["state"] == FINISHED_LOGIN).then_some(()))
    })?;
    check_logins_again(fleet)?;
    Ok(())
}

pub fn start_login(
    fleet: &mut Fleet,
    named: &NamedSubscription,
) -> Result<(), String> {
    let mut start = named.describe();
    start["command"] = json!("start_agent_login");
    start["place"] = json!(THIS_COMPUTER);
    fleet.run_on_machine(OWN_RUNNER_NAME, &start)?;
    Ok(())
}

pub fn check_logins_again(fleet: &mut Fleet) -> Result<Value, String> {
    let check = json!({ "command": "agent_login_status" });
    fleet.run_on_machine(OWN_RUNNER_NAME, &check)
}

pub fn list_reported_agents(fleet: &Fleet) -> Result<Vec<Value>, String> {
    let device_id = &fleet.runner(OWN_RUNNER_NAME)?.device_id;
    let mut reported = Vec::new();
    for entry in list_runners(fleet)? {
        let runner = &entry["runner"];
        if runner["device_id"] == *device_id {
            let agents = runner["agents"].as_array().cloned();
            reported.extend(agents.unwrap_or_default());
        }
    }
    Ok(reported)
}

fn list_logged_in(
    fleet: &Fleet,
    agent_kind: &str,
) -> Result<Vec<u64>, String> {
    let mut numbers = Vec::new();
    for agent in list_reported_agents(fleet)? {
        let is_wanted =
            agent["agent"] == agent_kind && agent["state"] == LOGGED_IN_STATE;
        if is_wanted {
            numbers.push(read_number(&agent));
        }
    }
    numbers.sort_unstable();
    Ok(numbers)
}

pub fn read_number(agent: &Value) -> u64 {
    agent["subscription"].as_u64().unwrap_or(1)
}

pub fn wait_for_logged_in(
    fleet: &Fleet,
    agent_kind: &str,
    expected: &[u64],
) -> Result<(), String> {
    let description = format!("{agent_kind} {expected:?} to be listed");
    wait_for(CLAIM_LIMIT, &description, || {
        let listed = list_logged_in(fleet, agent_kind)?;
        Ok((listed == expected).then_some(()))
    })
}

fn add_several_times(
    world: &mut AgentChoiceWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let first = read_name(&captured(captures, 0)?)?;
    for number in 1..=captures.numbers[0] {
        let added = NamedSubscription {
            program: first.program,
            number,
        };
        log_in(world.fleet()?, &added)?;
    }
    Ok(())
}

fn check_listed_count(
    world: &mut AgentChoiceWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let agent = read_name(&captured(captures, 0)?)?;
    let expected: Vec<u64> = (1..=captures.numbers[0]).collect();
    wait_for_logged_in(world.fleet()?, agent.program.kind, &expected)?;
    world.last_listed = expected.last().copied();
    Ok(())
}

fn check_last_name(
    world: &mut AgentChoiceWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let last = read_name(&captured(captures, 0)?)?;
    if world.last_listed != Some(last.number) {
        return Err(format!("the last one is {:?}", world.last_listed));
    }
    Ok(())
}

fn log_both_in(
    world: &mut AgentChoiceWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let first = read_name(&captured(captures, 0)?)?;
    let second = read_name(&captured(captures, 1)?)?;
    world.fleet()?.pair_runner(OWN_RUNNER_NAME)?;
    log_in(world.fleet()?, &first)?;
    log_in(world.fleet()?, &second)?;
    let expected = [first.number, second.number];
    wait_for_logged_in(world.fleet()?, first.program.kind, &expected)
}

fn start_task_for(
    world: &mut AgentChoiceWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    world.doer = Some(read_name(&captured(captures, 0)?)?.describe_doer());
    world.start_task_on_paired_runner()
}

fn check_account_used(
    world: &mut AgentChoiceWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let used = world.wait_for_agent_start()?.account;
    let expected = read_name(&captured(captures, 0)?)?.account();
    if used != expected {
        return Err(format!("the task ran with the account {used:?}"));
    }
    Ok(())
}

fn check_account_not_used(
    world: &mut AgentChoiceWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let used = world.wait_for_agent_start()?.account;
    let unwanted = read_name(&captured(captures, 0)?)?.account();
    if used == unwanted {
        return Err(format!("the task ran with the account {used:?}"));
    }
    Ok(())
}

fn remove_subscription(
    world: &mut AgentChoiceWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let mut removal = read_name(&captured(captures, 0)?)?.describe();
    removal["command"] = json!("remove_agent_subscription");
    removal["place"] = json!(THIS_COMPUTER);
    let fleet = world.fleet()?;
    world.left_login = fleet.run_on_machine(OWN_RUNNER_NAME, &removal)?;
    Ok(())
}

fn check_still_logged_in(
    world: &mut AgentChoiceWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let kept = read_name(&captured(captures, 0)?)?;
    check_logins_again(world.fleet()?)?;
    let expected = [kept.number];
    wait_for_logged_in(world.fleet()?, kept.program.kind, &expected)
}

fn check_no_longer_listed(
    world: &mut AgentChoiceWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let removed = read_name(&captured(captures, 0)?)?;
    let fleet = world.fleet()?;
    wait_for(CLAIM_LIMIT, "the removed agent to leave the list", || {
        let listed = list_logged_in(fleet, removed.program.kind)?;
        Ok((!listed.contains(&removed.number)).then_some(()))
    })
}

pub const SUBSCRIPTION_STEPS: &[StepDefinition<AgentChoiceWorld>] = &[
    StepDefinition {
        pattern: "no {string} is added on this computer",
        handler: log_in_nowhere,
    },
    StepDefinition {
        pattern: "the user adds {string} {int} times, each with its own \
                  login",
        handler: add_several_times,
    },
    StepDefinition {
        pattern: "Settings lists {int} separate agents of {string}",
        handler: check_listed_count,
    },
    StepDefinition {
        pattern: "the last of them is named {string}",
        handler: check_last_name,
    },
    StepDefinition {
        pattern: "{string} and {string} are logged in with different \
                  accounts",
        handler: log_both_in,
    },
    StepDefinition {
        pattern: "{string} and {string} are added on this computer",
        handler: log_both_in,
    },
    StepDefinition {
        pattern: "a runner starts a task for {string}",
        handler: start_task_for,
    },
    StepDefinition {
        pattern: "the task runs with the account of {string}",
        handler: check_account_used,
    },
    StepDefinition {
        pattern: "the account of {string} is not used",
        handler: check_account_not_used,
    },
    StepDefinition {
        pattern: "the user removes {string}",
        handler: remove_subscription,
    },
    StepDefinition {
        pattern: "{string} is still logged in",
        handler: check_still_logged_in,
    },
    StepDefinition {
        pattern: "{string} is no longer listed",
        handler: check_no_longer_listed,
    },
];
