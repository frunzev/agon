use std::thread::sleep;
use std::time::Duration;

use orchestration_core::device::{Device, DeviceRole};
use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;
use serde_json::json;

use crate::fleet::Fleet;
use crate::link_world::LinkWorld;
use crate::runners_steps::captured;

pub const CLIENT_ROLE: &str = "client";
const NOT_LET_IN: &str = "cannot prove who let it in";
const RUNNER_START_TIME: Duration = Duration::from_secs(5);

pub fn rewrite_device(
    fleet: &mut Fleet,
    name: &str,
    change: impl Fn(&mut Device),
) -> Result<(), String> {
    fleet.server.rewrite_state(|state| {
        for device in state.devices.values_mut() {
            if device.name == name {
                change(device);
            }
        }
    })
}

fn let_in_client(
    world: &mut LinkWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let machine_name = captured(captures, 0)?;
    world.fleet()?.pair_machine(&machine_name, CLIENT_ROLE)
}

fn list_as_runner(
    world: &mut LinkWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let machine_name = captured(captures, 0)?;
    rewrite_device(world.fleet()?, &machine_name, |device| {
        device.role = DeviceRole::ClientAndRunner;
    })
}

fn check_no_runner_work(
    world: &mut LinkWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let machine_name = captured(captures, 0)?;
    let fleet = world.fleet()?;
    let status =
        fleet.run_on_machine(&machine_name, &json!({ "command": "status" }));
    let refusal = status.err().unwrap_or_default();
    if !refusal.contains(NOT_LET_IN) {
        return Err(format!("{machine_name} took its new role: {refusal}"));
    }

    sleep(RUNNER_START_TIME);
    let device_id = &fleet.runner(&machine_name)?.device_id;
    let state = fleet.server.read_stored_state()?;
    if state.runners.keys().any(|runner| runner.0 == *device_id) {
        return Err(format!("{machine_name} works as a runner"));
    }
    Ok(())
}

pub const LYING_SERVER_STEPS: &[StepDefinition<LinkWorld>] = &[
    StepDefinition {
        pattern: "{string} was let in as a client only",
        handler: let_in_client,
    },
    StepDefinition {
        pattern: "the app server lists {string} as a runner",
        handler: list_as_runner,
    },
    StepDefinition {
        pattern: "{string} refuses to work as a runner",
        handler: check_no_runner_work,
    },
];
