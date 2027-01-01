use std::fs;

use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;

use super::sandbox_task_steps::{
    CODEX, FINISHED_RUN, last_start, read_record, require_account, run_task,
};
use crate::choose_agent::device::requirements::agent_subscription_names::read_name;
use crate::device::requirements::agent_choice_world::{
    AgentChoiceWorld, OWN_RUNNER_NAME,
};
use crate::support::error_description::describe;
use crate::support::requirements::agent_starts::{
    AgentStart, read_agent_starts,
};
use crate::support::requirements::fleet_work::{
    CLAIM_LIMIT, release_agent, show_run, wait_for_listening_agent,
};
use crate::support::requirements::runners_steps::captured;
use crate::support::waiting::wait_for;

const LIFETIME_FILE: &str = "login-lifetime";
const PROVIDER_FOLDER: &str = "login-provider";
const REFUSING_PROVIDER: &str = "refuses";
const TAKEN_TWICE: &str = "taken-twice";
const AN_HOUR: &str = "3600";
const A_MINUTE: &str = "60";
const RENEWED_START: &str = "renewed-";
const RAN_OUT: &str = "ran out; log in to";
const RENEWAL_RECORD: &str = "renewal";
const REFRESH_RECORD: &str = "refresh-token";

fn write_lifetime(
    world: &mut AgentChoiceWorld,
    seconds: &str,
) -> Result<(), String> {
    let records = world.fleet()?.records_folder();
    fs::write(records.join(LIFETIME_FILE), seconds).map_err(describe)
}

fn let_logins_last_an_hour(
    world: &mut AgentChoiceWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    write_lifetime(world, AN_HOUR)
}

fn let_logins_run_out(
    world: &mut AgentChoiceWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    write_lifetime(world, A_MINUTE)?;
    let records = world.fleet()?.records_folder();
    let provider = records.join(PROVIDER_FOLDER);
    fs::create_dir_all(&provider).map_err(describe)?;
    fs::write(provider.join(REFUSING_PROVIDER), "").map_err(describe)
}

fn check_nothing_to_renew(
    world: &mut AgentChoiceWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let start = last_start(world)?;
    let refresh_token = read_record(world, &start, REFRESH_RECORD)?;
    if !refresh_token.trim().is_empty() {
        return Err(format!("the task found {refresh_token:?}"));
    }
    Ok(())
}

fn require_renewal(
    world: &mut AgentChoiceWorld,
    start: &AgentStart,
) -> Result<String, String> {
    require_account(start, &read_name(CODEX)?)?;
    let provider = world.fleet()?.records_folder().join(PROVIDER_FOLDER);
    if provider.join(TAKEN_TWICE).exists() {
        return Err("the same login was renewed twice".to_owned());
    }
    let renewal = read_record(world, start, RENEWAL_RECORD)?;
    if renewal.starts_with(RENEWED_START) {
        return Ok(renewal);
    }
    Err(format!("the task used the login {renewal:?}"))
}

fn check_renewed(
    world: &mut AgentChoiceWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let start = last_start(world)?;
    require_renewal(world, &start).map(|_renewal| ())
}

fn start_failing_task(
    world: &mut AgentChoiceWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let named = read_name(&captured(captures, 0)?)?;
    world.doer = Some(named.describe_doer());
    world.plan_agent_key();
    world.start_task_on_paired_runner()
}

fn check_login_wanted(
    world: &mut AgentChoiceWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let expected = format!("{RAN_OUT} {}", captured(captures, 0)?);
    let run_id = world.run_id.clone().ok_or("no task was started")?;
    let fleet = world.fleet()?;
    wait_for(CLAIM_LIMIT, "the task to ask for the login", || {
        let run = show_run(fleet, &run_id)?;
        let failure = run["failure"].to_string();
        if run["status"] == FINISHED_RUN {
            return Err("the task ran without a login".to_owned());
        }
        Ok(failure.contains(&expected).then_some(()))
    })
}

fn start_working_task(
    world: &mut AgentChoiceWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let named = read_name(&captured(captures, 0)?)?;
    world.doer = Some(named.describe_doer());
    let agent_key = world.plan_agent_key();
    world.start_task_on_paired_runner()?;
    let fleet = world.fleet()?;
    wait_for_listening_agent(fleet, &agent_key)?;
    let mut starts = read_agent_starts(fleet.records_folder(), &agent_key)?;
    let start = starts.pop().ok_or("no agent was started")?;
    let renewal = require_renewal(world, &start)?;
    world.earlier_renewal = Some(renewal);
    Ok(())
}

fn open_again(world: &mut AgentChoiceWorld) -> Result<(), String> {
    let agent_key = world.agent_key.clone().ok_or("no task was started")?;
    let fleet = world.fleet()?;
    release_agent(fleet, &agent_key)?;
    fleet.restart_machine(OWN_RUNNER_NAME)
}

fn close_and_open_again(
    world: &mut AgentChoiceWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    world.fleet()?.runner_mut(OWN_RUNNER_NAME)?.quit()?;
    open_again(world)
}

fn crash_and_open_again(
    world: &mut AgentChoiceWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    world.fleet()?.runner_mut(OWN_RUNNER_NAME)?.kill();
    open_again(world)
}

fn check_renewed_login(
    world: &mut AgentChoiceWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let start = run_task(world, &read_name(CODEX)?, None)?;
    let renewal = require_renewal(world, &start)?;
    if world.earlier_renewal.as_ref() == Some(&renewal) {
        return Err("the login was not renewed again".to_owned());
    }
    Ok(())
}

pub const SANDBOX_RENEWAL_STEPS: &[StepDefinition<AgentChoiceWorld>] = &[
    StepDefinition {
        pattern: "a login of {string} lasts only an hour",
        handler: let_logins_last_an_hour,
    },
    StepDefinition {
        pattern: "a login of {string} lasts only a minute and cannot be \
                  renewed",
        handler: let_logins_run_out,
    },
    StepDefinition {
        pattern: "the task finds nothing that could renew the login of \
                  {string}",
        handler: check_nothing_to_renew,
    },
    StepDefinition {
        pattern: "the task uses a renewed login",
        handler: check_renewed,
    },
    StepDefinition {
        pattern: "a task for {string} starts in the sandbox",
        handler: start_failing_task,
    },
    StepDefinition {
        pattern: "the task says that the user has to log in to {string} again",
        handler: check_login_wanted,
    },
    StepDefinition {
        pattern: "a task for {string} works with a renewed login",
        handler: start_working_task,
    },
    StepDefinition {
        pattern: "the app is closed and is opened again",
        handler: close_and_open_again,
    },
    StepDefinition {
        pattern: "the app crashes and is opened again",
        handler: crash_and_open_again,
    },
    StepDefinition {
        pattern: "the next task uses a newly renewed login",
        handler: check_renewed_login,
    },
];
