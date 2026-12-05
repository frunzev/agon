use std::process::Command;

use orchestration_p2p::peer_address::add_same_machine_addresses;
use orchestration_p2p::peer_configuration::RelayChoice;
use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;
use serde_json::json;

use crate::fleet::Fleet;
use crate::fleet_text::describe;
use crate::fleet_work::CLAIM_LIMIT;
use crate::link_endpoints::{bind_peer_endpoint, draw_endpoint_secret};
use crate::link_world::LinkWorld;
use crate::runners_steps::captured;
use crate::waiting::wait_for;
use crate::watched_runs::{
    ask_to_watch, find_runner_address, plan_watched_step, read_watch_reply,
    start_run_on,
};

const PORT_LISTING_PROGRAM: &str = "lsof";
const WATCHED_TASK_TITLE: &str = "Watched work";

fn start_app_server(
    world: &mut LinkWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    world.fleet().map(|_fleet| ())
}

fn place_runner_without_open_ports(
    world: &mut LinkWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let runner_name = captured(captures, 0)?;
    world.runner_name = Some(runner_name.clone());
    world.place(runner_name, captured(captures, 1)?);
    Ok(())
}

fn list_listening_ports(process_id: u32) -> Result<String, String> {
    let listing = Command::new(PORT_LISTING_PROGRAM)
        .args(["-nP", "-a", "-p", &process_id.to_string()])
        .args(["-iTCP", "-sTCP:LISTEN"])
        .output()
        .map_err(describe)?;
    Ok(String::from_utf8_lossy(&listing.stdout).into_owned())
}

fn start_runner(
    world: &mut LinkWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let runner_name = captured(captures, 0)?;
    let fleet = world.fleet()?;
    fleet.pair_runner(&runner_name)?;
    let process_id = fleet.runner(&runner_name)?.process_id();
    let process_id = process_id.ok_or("the runner process is gone")?;
    let listening_ports = list_listening_ports(process_id)?;
    if !listening_ports.is_empty() {
        return Err(format!("{runner_name} opened ports: {listening_ports}"));
    }
    Ok(())
}

fn is_runner_online(fleet: &Fleet, device_id: &str) -> Result<bool, String> {
    let runners = fleet.run(&json!({
        "command": "list_runners",
        "workspace_id": fleet.workspace_id,
    }))?;
    let listed = runners["runners"].as_array().cloned().unwrap_or_default();
    Ok(listed.iter().any(|entry| {
        let runner = &entry["runner"];
        runner["device_id"] == device_id && runner["online"] == true
    }))
}

fn check_runner_online(
    world: &mut LinkWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let runner_name = captured(captures, 0)?;
    let fleet = world.fleet()?;
    let device_id = fleet.runner(&runner_name)?.device_id.clone();
    wait_for(CLAIM_LIMIT, "the runner to be online", || {
        Ok(is_runner_online(fleet, &device_id)?.then_some(()))
    })
}

fn place_unpaired_machine(
    world: &mut LinkWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let machine_name = captured(captures, 0)?;
    world.place(machine_name.clone(), captured(captures, 1)?);
    let runtime = world.runtime_handle()?;
    let secret = draw_endpoint_secret()?;
    let endpoint =
        runtime.block_on(bind_peer_endpoint(secret, RelayChoice::Disabled))?;
    world.resources.endpoints.insert(machine_name, endpoint);
    Ok(())
}

fn connect_to_paired_runner(
    world: &mut LinkWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let machine_name = captured(captures, 0)?;
    let runner_name = captured(captures, 1)?;
    let fleet = world.fleet()?;
    let step = plan_watched_step();
    let watched = start_run_on(fleet, &runner_name, WATCHED_TASK_TITLE, step)?;
    let run_id = watched.read_run_id()?;
    let device_id = fleet.runner(&runner_name)?.device_id.clone();
    let runner_address = find_runner_address(fleet, &device_id)?;
    let runner_address = add_same_machine_addresses(runner_address);

    let runtime = world.runtime_handle()?;
    let machine = world.endpoint(&machine_name)?;
    let watch_outcome =
        runtime.block_on(ask_to_watch(machine, &runner_address, run_id));
    world.outcome = Some(read_watch_reply(watch_outcome));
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
        handler: place_runner_without_open_ports,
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
        pattern: "the machine {string} is on the network {string} unpaired",
        handler: place_unpaired_machine,
    },
    StepDefinition {
        pattern: "{string} connects to the runner {string}",
        handler: connect_to_paired_runner,
    },
];
