use std::slice;

use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;

use crate::support::error_description::describe;
use crate::support::requirements::agent_programs::install_program;
use crate::support::requirements::agent_starts::read_agent_starts;
use crate::support::requirements::fleet::Fleet;
use crate::support::requirements::fleet_work::{
    CLAIM_LIMIT, show_run, start_workflow_task,
};
use crate::support::requirements::protection_steps::fresh_runner_name;
use crate::support::requirements::runners_steps::captured;
use crate::support::requirements::secure_world::{
    SecureWorld, pair_named_runner,
};
use crate::support::requirements::task_place_steps::{
    choose_only_offer, read_place,
};
use crate::support::requirements::watched_runs::WatchedRun;
use crate::support::simulated_engine::SimulatedEngine;
use crate::support::waiting::wait_for;

pub const ENGINE_PROGRAMS: [&str; 2] = ["docker", "podman"];
const CLOSED_NETWORK_OPTION: &str = "--internal";
const FAILED_STATUS: &str = "failed";
const OPEN_NETWORK_REASON: &str =
    "could not limit which sites the agent reaches";

fn choose_agent_place(
    world: &mut SecureWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let runner_name = pair_named_runner(world, captures)?;
    let place = read_place(&captured(captures, 1)?)?;
    let fleet = world.fleet()?;
    let engine = install_simulated_engine(fleet, &runner_name)?;

    fleet.agent_place = place;
    choose_only_offer(fleet, &runner_name, place)?;
    world.container_engine = Some(engine);
    world.fresh_runner = Some(runner_name);
    Ok(())
}

pub fn install_simulated_engine(
    fleet: &Fleet,
    runner_name: &str,
) -> Result<SimulatedEngine, String> {
    let engine = SimulatedEngine::new().map_err(describe)?;
    let home = fleet.runner(runner_name)?.home.path();
    for program in ENGINE_PROGRAMS {
        install_program(home, program, &engine.describe_program())?;
    }
    Ok(engine)
}

fn container_engine(world: &SecureWorld) -> Result<&SimulatedEngine, String> {
    let engine = world.container_engine.as_ref();
    engine.ok_or_else(|| "no runner runs agents in containers".to_owned())
}

fn check_nothing_left(
    world: &mut SecureWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let engine = container_engine(world)?;
    wait_for(CLAIM_LIMIT, "the container network to be gone", || {
        let left_items = engine.list_items().map_err(describe)?;
        Ok(left_items.is_empty().then_some(()))
    })
}

fn refuse_closed_networks(
    world: &mut SecureWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let engine = container_engine(world)?;
    engine.refuse(CLOSED_NETWORK_OPTION).map_err(describe)
}

fn start_task_on_runner(
    world: &mut SecureWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let step = world.plan_step();
    let steps = slice::from_ref(&step);
    let title = captured(captures, 0)?;
    let run_id = start_workflow_task(world.fleet()?, &title, steps)?;
    world.refused_run = Some(WatchedRun {
        title,
        run_id,
        runner_name: fresh_runner_name(world)?,
        step,
    });
    Ok(())
}

fn refused_run(world: &SecureWorld) -> Result<WatchedRun, String> {
    let refused = world.refused_run.clone();
    refused.ok_or_else(|| "no task was started".to_owned())
}

fn check_agent_never_started(
    world: &mut SecureWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let refused = refused_run(world)?;
    let fleet = world.fleet()?;
    let records = fleet.records_folder();
    wait_for(CLAIM_LIMIT, "the task to fail", || {
        let starts = read_agent_starts(records, &refused.step.agent_key)?;
        if !starts.is_empty() {
            return Err("the agent started".to_owned());
        }
        let run = show_run(fleet, &refused.run_id)?;
        Ok((run["status"] == FAILED_STATUS).then_some(()))
    })
}

fn check_open_network_told(
    world: &mut SecureWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let refused = refused_run(world)?;
    let run = show_run(world.fleet()?, &refused.run_id)?;
    let reason = run["failure"]["reason"].as_str().unwrap_or_default();
    if !reason.contains(OPEN_NETWORK_REASON) {
        return Err(format!("the task failed because {reason:?}"));
    }
    Ok(())
}

pub const CONTAINER_NETWORK_STEPS: &[StepDefinition<SecureWorld>] = &[
    StepDefinition {
        pattern: "the runner {string} runs agents only {string}",
        handler: choose_agent_place,
    },
    StepDefinition {
        pattern: "nothing of the container network is left after the task",
        handler: check_nothing_left,
    },
    StepDefinition {
        pattern: "its containers cannot be cut off from the network",
        handler: refuse_closed_networks,
    },
    StepDefinition {
        pattern: "the task {string} starts on it",
        handler: start_task_on_runner,
    },
    StepDefinition {
        pattern: "the agent never starts",
        handler: check_agent_never_started,
    },
    StepDefinition {
        pattern: "the task says that the reachable sites cannot be limited",
        handler: check_open_network_told,
    },
];
