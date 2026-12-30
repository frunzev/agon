use agon_modules::devices::StoredRunToken;
use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;

use crate::support::error_description::describe;
use crate::support::git_origin::LOCAL_REPOSITORY_ADDRESS;
use crate::support::kept_keys::copy_kept_keys;
use crate::support::requirements::fleet_work::{
    release_agent, wait_for_step_status,
};
use crate::support::requirements::runners_steps::captured;
use crate::support::requirements::secure_world::SecureWorld;
use crate::support::requirements::stored_runs::read_stored_run;
use crate::support::requirements::watched_runs::{WatchedRun, start_run_on};

const DONE_STATUS: &str = "done";

fn start_run(
    world: &mut SecureWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let runner_name = captured(captures, 0)?;
    let title = captured(captures, 1)?;
    let step = world.plan_step();
    let fleet = world.fleet()?;
    let watched = start_run_on(fleet, &runner_name, &title, step)?;
    world.token_run = Some(watched);
    Ok(())
}

fn token_run(world: &SecureWorld) -> Result<WatchedRun, String> {
    let watched = world.token_run.clone();
    watched.ok_or_else(|| "no run was started".to_owned())
}

fn read_run_token(
    world: &mut SecureWorld,
    watched: &WatchedRun,
) -> Result<Option<StoredRunToken>, String> {
    let stored_run = read_stored_run(&world.fleet()?.server, &watched.run_id)?;
    Ok(stored_run.run_tokens.get(&watched.step.name).cloned())
}

fn check_token_scope(
    world: &mut SecureWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let watched = token_run(world)?;
    let token = read_run_token(world, &watched)?;
    let token = token.ok_or("the app server gave the run no token")?;
    let keyring = copy_kept_keys(world.fleet()?.client_data_folder())?;
    let mut opened = Vec::new();
    for address in &token.repositories {
        opened.push(keyring.open_address(address).map_err(describe)?);
    }
    if opened != [LOCAL_REPOSITORY_ADDRESS] {
        return Err(format!("the token opens {opened:?}"));
    }
    Ok(())
}

fn check_token_ends(
    world: &mut SecureWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let watched = token_run(world)?;
    if read_run_token(world, &watched)?.is_none() {
        return Err("the run has no token to stop".to_owned());
    }
    let fleet = world.fleet()?;
    release_agent(fleet, &watched.step.agent_key)?;
    wait_for_step_status(
        fleet,
        &watched.run_id,
        &watched.step.name,
        DONE_STATUS,
    )?;
    if read_run_token(world, &watched)?.is_some() {
        return Err("the ended run still holds its token".to_owned());
    }
    Ok(())
}

pub const RUN_TOKEN_STEPS: &[StepDefinition<SecureWorld>] = &[
    StepDefinition {
        pattern: "the runner {string} starts a run of {string}",
        handler: start_run,
    },
    StepDefinition {
        pattern: "the run gets a token for its project's repos only",
        handler: check_token_scope,
    },
    StepDefinition {
        pattern: "the token stops working when the run ends",
        handler: check_token_ends,
    },
];
