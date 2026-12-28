use std::collections::BTreeSet;
use std::process::Command;

use orchestration_node::link_network::list_waiting_ports;
use orchestration_node::node_configuration::LinkNetworkChoice;
use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;

use crate::fleet_text::describe;
use crate::link_endpoints::open_new_point;
use crate::link_steps::place_runner;
use crate::link_world::LinkWorld;
use crate::listed_runners::wait_for_runner_online;
use crate::runners_steps::captured;
use crate::watched_runs::{
    ask_to_watch, find_runner_address, plan_watched_step, read_runner_reply,
    start_run_on,
};

const PORT_LISTING_PROGRAM: &str = "lsof";
const LISTENING_PORTS: &[&str] = &["-iTCP", "-sTCP:LISTEN"];
const LINK_PORTS: &[&str] = &["-iUDP", "-Fn"];
const PLACE_FIELD: char = 'n';
const OWN_COMPUTER: &str = "127.0.0.1:";
const EARLIER_PORT: u16 = 40_000;
const WATCHED_TASK_TITLE: &str = "Watched work";

fn start_app_server(
    world: &mut LinkWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    world.fleet().map(|_fleet| ())
}

fn list_ports(process_id: u32, choice: &[&str]) -> Result<String, String> {
    let listing = Command::new(PORT_LISTING_PROGRAM)
        .args(["-nP", "-a", "-p", &process_id.to_string()])
        .args(choice)
        .output()
        .map_err(describe)?;
    Ok(String::from_utf8_lossy(&listing.stdout).into_owned())
}

fn find_process_id(
    world: &mut LinkWorld,
    runner_name: &str,
) -> Result<u32, String> {
    let process_id = world.fleet()?.runner(runner_name)?.process_id();
    process_id.ok_or_else(|| "the runner process is gone".to_owned())
}

fn start_runner(
    world: &mut LinkWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let runner_name = captured(captures, 0)?;
    world.fleet()?.pair_runner(&runner_name)?;
    let process_id = find_process_id(world, &runner_name)?;
    let listening_ports = list_ports(process_id, LISTENING_PORTS)?;
    if !listening_ports.is_empty() {
        return Err(format!("{runner_name} opened ports: {listening_ports}"));
    }
    Ok(())
}

fn check_waiting_port(
    _world: &mut LinkWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let choice = LinkNetworkChoice::EveryNetwork;
    let ports = list_waiting_ports(choice, Some(EARLIER_PORT));
    let first_port = ports.first().copied().map(u64::from);
    if first_port != captures.numbers.first().copied() {
        return Err(format!("the machine waits on {ports:?}"));
    }
    Ok(())
}

fn check_router_not_asked(
    world: &mut LinkWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let process_id = find_process_id(world, &captured(captures, 0)?)?;
    let listing = list_ports(process_id, LINK_PORTS)?;
    let places: BTreeSet<&str> = listing
        .lines()
        .filter_map(|line| line.strip_prefix(PLACE_FIELD))
        .collect();
    let is_only_own_link = places.len() == 1
        && places.iter().all(|place| place.starts_with(OWN_COMPUTER));
    if !is_only_own_link {
        return Err(format!("the machine also talks through {places:?}"));
    }
    Ok(())
}

fn check_runner_online(
    world: &mut LinkWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let runner_name = captured(captures, 0)?;
    let fleet = world.fleet()?;
    let device_id = fleet.runner(&runner_name)?.device_id.clone();
    wait_for_runner_online(fleet, &device_id)
}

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
        pattern: "the app server is on the network {string}",
        handler: start_app_server,
    },
    StepDefinition {
        pattern: "the runner {string} is on the network {string} with no \
                  open ports",
        handler: place_runner,
    },
    StepDefinition {
        pattern: "{string} starts",
        handler: start_runner,
    },
    StepDefinition {
        pattern: "{string} is online on the app server",
        handler: check_runner_online,
    },
    StepDefinition {
        pattern: "the runner {string} has an internet address",
        handler: start_app_server,
    },
    StepDefinition {
        pattern: "{string} waits for its machines on port {int}",
        handler: check_waiting_port,
    },
    StepDefinition {
        pattern: "{string} asked the router for nothing",
        handler: check_router_not_asked,
    },
    StepDefinition {
        pattern: "the machine {string} is on the network {string} unpaired",
        handler: place_unpaired_machine,
    },
    StepDefinition {
        pattern: "{string} connects to the runner {string}",
        handler: connect_to_paired_runner,
    },
];
