use std::fs;

use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::step_pattern::StepCaptures;
use serde_json::Value;

use super::terminal_steps::check_refused_with;
use crate::support::error_description::describe;
use crate::support::requirements::agent_programs::install_program;
use crate::support::requirements::container_network_steps::install_simulated_engine;
use crate::support::requirements::fleet::Fleet;
use crate::support::requirements::listed_runners::wait_for_runner_online;
use crate::support::requirements::place_change_steps::offer_places;
use crate::support::requirements::runners_steps::captured;
use crate::support::requirements::task_place_steps::{
    choose_only_offer, read_place,
};
use crate::support::requirements::terminal_world::TerminalWorld;
use crate::support::requirements::watched_runs::{
    WatchedRun, plan_watched_step, start_run_on,
};
use crate::support::simulated_engine::SimulatedEngine;

pub const ENGINE_PROGRAM: &str = "docker";
const BOTH_PLACES: [&str; 2] = ["container", "local_process"];
const SILENT_SEARCH: &str = "#!/bin/sh
case \"$4\" in *task-folder=*) exec sleep 30 ;; esac
";

pub fn start_placed_run(
    fleet: &mut Fleet,
    runner_name: &str,
    title: &str,
    place: &'static str,
) -> Result<(SimulatedEngine, WatchedRun), String> {
    fleet.pair_runner(runner_name)?;
    let engine = install_simulated_engine(fleet, runner_name)?;
    let device_id = fleet.runner(runner_name)?.device_id.clone();
    wait_for_runner_online(fleet, &device_id)?;
    offer_places(fleet, runner_name, &BOTH_PLACES)?;

    fleet.agent_place = place;
    let step = plan_watched_step();
    let watched = start_run_on(fleet, runner_name, title, step)?;
    watched.wait_for_task_folder(fleet)?;
    Ok((engine, watched))
}

pub fn start_task_in_place(
    world: &mut TerminalWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let title = captured(captures, 0)?;
    let place = read_place(&captured(captures, 1)?)?;
    let runner_name = captured(captures, 2)?;
    world.pair_runner(&runner_name)?;

    let fleet = world.fleet()?;
    let (engine, watched) =
        start_placed_run(fleet, &runner_name, &title, place)?;
    world.container_engine = Some(engine);
    world.watched_run = Some(watched);
    Ok(())
}

pub fn silence_docker(
    world: &mut TerminalWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let engine = world.container_engine.as_ref();
    let engine = engine.ok_or("no runner has Docker")?;
    let program = format!("{SILENT_SEARCH}{}", engine.describe_program());

    let runner_name = captured(captures, 0)?;
    let home = world.fleet()?.runner(&runner_name)?.home.path();
    install_program(home, ENGINE_PROGRAM, &program)
}

pub fn lay_file_in_home_folder(
    world: &mut TerminalWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let runner_name = captured(captures, 0)?;
    let home = world.fleet()?.runner(&runner_name)?.home.path();
    let file = home.join(captured(captures, 1)?);
    let line = format!("{}\n", captured(captures, 2)?);
    fs::write(file, line).map_err(describe)
}

pub fn offer_only_place_now(
    world: &mut TerminalWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let runner_name = captured(captures, 0)?;
    let place = read_place(&captured(captures, 1)?)?;
    choose_only_offer(world.fleet()?, &runner_name, place)
}

pub fn ask_for_task_terminal(
    world: &mut TerminalWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let opening = world.open_task_terminal(&captured(captures, 0)?);
    world.request_outcome = Some(opening.map(|()| Value::Null));
    Ok(())
}

pub fn check_user_told(
    world: &mut TerminalWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    check_refused_with(world, &captured(captures, 0)?)
}
