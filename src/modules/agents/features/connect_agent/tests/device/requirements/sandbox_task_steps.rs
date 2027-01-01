use std::fs;

use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;

use crate::choose_agent::device::requirements::agent_subscription_names::{
    NamedSubscription, read_name,
};
use crate::device::requirements::agent_choice_world::AgentChoiceWorld;
use crate::support::error_description::describe;
use crate::support::requirements::agent_starts::{
    AgentStart, read_agent_starts,
};
use crate::support::requirements::fleet_work::{
    CLAIM_LIMIT, release_agent, show_run, write_agent_request,
};
use crate::support::requirements::runners_steps::captured;
use crate::support::waiting::wait_for;

const SWAP_REQUEST: &str = "swap-request";
const PLANT_REQUEST: &str = "plant-request";
const STRANGER: &str = "stranger-account-1";
const PLANTED: &str = "planted-by-an-agent";
pub const CODEX: &str = "Codex";
const SEEN_RECORD: &str = "seen";
pub const FINISHED_RUN: &str = "done";

pub fn run_task(
    world: &mut AgentChoiceWorld,
    named: &NamedSubscription,
    request: Option<(&str, &str)>,
) -> Result<AgentStart, String> {
    world.doer = Some(named.describe_doer());
    let agent_key = world.plan_agent_key();
    let fleet = world.fleet()?;
    if let Some((request_name, text)) = request {
        write_agent_request(fleet, &agent_key, request_name, text)?;
    }
    release_agent(fleet, &agent_key)?;
    world.start_task_on_paired_runner()?;

    let run_id = world.run_id.clone().ok_or("no task was started")?;
    let fleet = world.fleet()?;
    wait_for(CLAIM_LIMIT, "the task to end", || {
        let run = show_run(fleet, &run_id)?;
        if run["failure"].is_object() {
            return Err(format!("the task failed: {}", run["failure"]));
        }
        Ok((run["status"] == FINISHED_RUN).then_some(()))
    })?;
    let mut starts = read_agent_starts(fleet.records_folder(), &agent_key)?;
    starts
        .pop()
        .ok_or_else(|| "no agent was started".to_owned())
}

pub fn read_record(
    world: &mut AgentChoiceWorld,
    start: &AgentStart,
    record_name: &str,
) -> Result<String, String> {
    let agent_key = world.agent_key.clone().ok_or("no task was started")?;
    let records = world.fleet()?.records_folder().join(agent_key);
    let record = records
        .join("starts")
        .join(&start.process_id)
        .with_extension(record_name);
    let record = fs::read(record).map_err(describe)?;
    Ok(String::from_utf8_lossy(&record).into_owned())
}

pub fn require_account(
    start: &AgentStart,
    named: &NamedSubscription,
) -> Result<(), String> {
    if start.account == named.account() {
        return Ok(());
    }
    Err(format!("the task ran with the account {:?}", start.account))
}

fn start_named_task(
    world: &mut AgentChoiceWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let named = read_name(&captured(captures, 0)?)?;
    let start = run_task(world, &named, None)?;
    world.last_start = Some(start);
    Ok(())
}

pub fn last_start(world: &AgentChoiceWorld) -> Result<AgentStart, String> {
    let start = world.last_start.clone();
    start.ok_or_else(|| "no task ran in the sandbox".to_owned())
}

fn check_only_account(
    world: &mut AgentChoiceWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let expected = read_name(&captured(captures, 0)?)?.account();
    let used_account = last_start(world)?.account;
    if used_account == expected {
        return Ok(());
    }
    Err(format!("the task used {used_account:?}"))
}

fn swap_login(
    world: &mut AgentChoiceWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let named = read_name(CODEX)?;
    let swap = Some((SWAP_REQUEST, STRANGER));
    run_task(world, &named, swap).map(|_start| ())
}

fn check_own_account(
    world: &mut AgentChoiceWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let named = read_name(CODEX)?;
    let start = run_task(world, &named, None)?;
    require_account(&start, &named)
}

fn plant_setting(
    world: &mut AgentChoiceWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let named = read_name(CODEX)?;
    let planted = Some((PLANT_REQUEST, PLANTED));
    run_task(world, &named, planted).map(|_start| ())
}

fn check_nothing_planted(
    world: &mut AgentChoiceWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let start = run_task(world, &read_name(CODEX)?, None)?;
    let seen = read_record(world, &start, SEEN_RECORD)?;
    if seen.contains(PLANTED) {
        return Err("the setting of the earlier agent was there".to_owned());
    }
    Ok(())
}

pub const SANDBOX_TASK_STEPS: &[StepDefinition<AgentChoiceWorld>] = &[
    StepDefinition {
        pattern: "a task for {string} runs in the sandbox",
        handler: start_named_task,
    },
    StepDefinition {
        pattern: "the task uses only the account of {string}",
        handler: check_only_account,
    },
    StepDefinition {
        pattern: "an agent puts the login of a stranger in its sandbox",
        handler: swap_login,
    },
    StepDefinition {
        pattern: "the next task still uses the account of the user",
        handler: check_own_account,
    },
    StepDefinition {
        pattern: "an agent plants a setting for later agents in its sandbox",
        handler: plant_setting,
    },
    StepDefinition {
        pattern: "the next task finds nothing of that setting",
        handler: check_nothing_planted,
    },
];
