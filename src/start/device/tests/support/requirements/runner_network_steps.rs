use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;

use crate::support::requirements::link_endpoints::open_new_point;
use crate::support::requirements::link_world::LinkWorld;
use crate::support::requirements::runners_steps::captured;
use crate::support::requirements::watched_runs::{
    ask_to_watch, find_runner_address, plan_watched_step, read_runner_reply,
    start_run_on,
};

const WATCHED_TASK_TITLE: &str = "Watched work";

fn place_unpaired_machine(
    world: &mut LinkWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let machine_name = captured(captures, 0)?;
    world.place(machine_name.clone(), captured(captures, 1)?);
    let runtime = world.runtime_handle()?;
    let link_point = open_new_point(&runtime)?;
    world.resources.link_points.insert(machine_name, link_point);
    Ok(())
}

fn connect_to_paired_runner(
    world: &mut LinkWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let machine_name = captured(captures, 0)?;
    let runner_name = captured(captures, 1)?;
    connect_to_runner(world, &machine_name, &runner_name)
}

pub fn connect_to_runner(
    world: &mut LinkWorld,
    machine_name: &str,
    runner_name: &str,
) -> Result<(), String> {
    let fleet = world.fleet()?;
    let step = plan_watched_step();
    let watched = start_run_on(fleet, runner_name, WATCHED_TASK_TITLE, step)?;
    let run_id = watched.read_run_id()?;
    let device_id = fleet.runner(runner_name)?.device_id.clone();
    let runner_address = find_runner_address(fleet, &device_id)?;

    let runtime = world.runtime_handle()?;
    let machine = world.link_point(machine_name)?;
    let watch_outcome =
        runtime.block_on(ask_to_watch(machine, &runner_address, run_id));
    world.outcome = Some(read_runner_reply(watch_outcome));
    world.trust.watched_run = Some(watched);
    Ok(())
}

pub const RUNNER_NETWORK_STEPS: &[StepDefinition<LinkWorld>] = &[
    StepDefinition {
        pattern: "the machine {string} is on the network {string} unpaired",
        handler: place_unpaired_machine,
    },
    StepDefinition {
        pattern: "{string} connects to the runner {string}",
        handler: connect_to_paired_runner,
    },
];
