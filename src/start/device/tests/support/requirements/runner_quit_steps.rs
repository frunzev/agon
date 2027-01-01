use std::time::{Duration, Instant};

use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;

use super::agent_starts::{find_only_living_agent, read_agent_starts};
use super::approvals_world::NEVER_ASKING_POLICY;
use super::fleet::Fleet;
use super::fleet_work::{PlannedStep, wait_for_listening_agent};
use super::runner_restart_steps::wait_for_more_agent_starts;
use super::runners_steps::{captured, captured_pair};
use super::runners_world::RunnersWorld;
use super::sandbox_limit_steps::install_simulated_engine;
use super::task_agents::ASKING_POLICY;
use super::task_place_steps::{SANDBOX_LABEL, choose_only_offer, read_place};
use crate::support::error_description::describe;
use crate::support::process_survival::outlives_the_stop;

pub fn wait_for_agent_at_work(
    world: &mut RunnersWorld,
    earlier_start_count: usize,
) -> Result<String, String> {
    let (_run_id, step) = world.find_step_at_work()?;
    let fleet = world.fleet()?;
    wait_for_more_agent_starts(fleet, &step.agent_key, earlier_start_count)?;
    Ok(step.agent_key)
}

pub fn start_agent_in(
    world: &mut RunnersWorld,
    place: &'static str,
    runner_name: &str,
    title: &str,
) -> Result<PlannedStep, String> {
    world.pair_runner(runner_name)?;

    let fleet = world.fleet()?;
    let engine = install_simulated_engine(fleet, runner_name)?;
    fleet.agent_place = place;
    choose_only_offer(fleet, runner_name, place)?;
    world.sandbox_engine = Some(engine);
    world.start_task_on(runner_name, title)
}

fn start_agent_in_the_sandbox(
    world: &mut RunnersWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let (runner_name, title) = captured_pair(captures)?;
    let place = read_place(SANDBOX_LABEL)?;
    start_agent_in(world, place, &runner_name, &title).map(|_step| ())
}

fn start_agent_with(
    world: &mut RunnersWorld,
    captures: &StepCaptures,
    approval_policy: &'static str,
) -> Result<(), String> {
    let (runner_name, title) = captured_pair(captures)?;
    world.fleet()?.approval_policy = approval_policy;
    world.start_task_on(&runner_name, &title).map(|_step| ())
}

fn start_never_asking_agent(
    world: &mut RunnersWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    start_agent_with(world, captures, NEVER_ASKING_POLICY)
}

fn start_asking_agent(
    world: &mut RunnersWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    start_agent_with(world, captures, ASKING_POLICY)
}

fn end_the_app_by_force(
    world: &mut RunnersWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let runner_name = captured(captures, 0)?;
    let agent_key = wait_for_agent_at_work(world, 0)?;
    wait_for_listening_agent(world.fleet()?, &agent_key)?;
    world.fleet()?.runner_mut(&runner_name)?.kill();
    Ok(())
}

fn quit_the_app(
    world: &mut RunnersWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let runner_name = captured(captures, 0)?;
    wait_for_agent_at_work(world, 0)?;

    let quitting_started = Instant::now();
    world.fleet()?.runner_mut(&runner_name)?.quit()?;
    world.quitting_time = Some(quitting_started.elapsed());
    Ok(())
}

fn open_the_app_again(
    world: &mut RunnersWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    world.fleet()?.restart_machine(&captured(captures, 0)?)
}

fn check_closed_in_time(
    world: &mut RunnersWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let seconds = captures.numbers.first().ok_or("the limit is missing")?;
    let quitting_time = world.quitting_time.ok_or("nobody quit the app")?;
    if quitting_time > Duration::from_secs(*seconds) {
        return Err(format!("the app was closed after {quitting_time:?}"));
    }
    Ok(())
}

pub fn ensure_no_agent_lasts(
    fleet: &Fleet,
    agent_key: &str,
) -> Result<(), String> {
    for start in read_agent_starts(fleet.records_folder(), agent_key)? {
        if outlives_the_stop(&start.process_id).map_err(describe)? {
            return Err(format!("an agent of {agent_key} still works"));
        }
    }
    Ok(())
}

fn check_no_agent_works(
    world: &mut RunnersWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let (_run_id, step) = world.find_step_at_work()?;
    ensure_no_agent_lasts(world.fleet()?, &step.agent_key)
}

fn check_one_agent_works(
    world: &mut RunnersWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let runner_name = captured(captures, 0)?;
    let agent_key = wait_for_agent_at_work(world, 1)?;

    let records = world.fleet()?.records_folder();
    let living_agent = find_only_living_agent(records, &agent_key)?;
    if living_agent.is_none() {
        return Err(format!("no agent works on {runner_name}"));
    }
    Ok(())
}

fn check_no_sandbox_left(
    world: &mut RunnersWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let runner_name = captured(captures, 0)?;
    let engine = world.sandbox_engine.as_ref();
    let engine = engine.ok_or("no agent worked in the sandbox")?;
    let left_items = engine.list_working_machines().map_err(describe)?;
    if !left_items.is_empty() {
        return Err(format!("{runner_name} still holds {left_items:?}"));
    }
    Ok(())
}

pub const QUIT_STEPS: &[StepDefinition<RunnersWorld>] = &[
    StepDefinition {
        pattern: "an agent on {string} works on {string} in the sandbox",
        handler: start_agent_in_the_sandbox,
    },
    StepDefinition {
        pattern: "an agent on {string} works on {string} and never asks",
        handler: start_never_asking_agent,
    },
    StepDefinition {
        pattern: concat!(
            "an agent on {string} works on {string} ",
            "and asks before risky actions",
        ),
        handler: start_asking_agent,
    },
    StepDefinition {
        pattern: "the app on {string} is ended by force",
        handler: end_the_app_by_force,
    },
    StepDefinition {
        pattern: "the user quits the app on {string}",
        handler: quit_the_app,
    },
    StepDefinition {
        pattern: "the user opens the app on {string} again",
        handler: open_the_app_again,
    },
    StepDefinition {
        pattern: "the app is closed within {int} seconds",
        handler: check_closed_in_time,
    },
    StepDefinition {
        pattern: "no agent works on {string} any more",
        handler: check_no_agent_works,
    },
    StepDefinition {
        pattern: "only one agent works on {string}",
        handler: check_one_agent_works,
    },
    StepDefinition {
        pattern: "no sandbox is left on {string}",
        handler: check_no_sandbox_left,
    },
];
