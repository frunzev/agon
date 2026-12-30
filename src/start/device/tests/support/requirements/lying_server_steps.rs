use std::thread::sleep;
use std::time::Duration;

use agon_modules::devices::{Device, DeviceRole};
use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;
use serde_json::json;

use crate::support::requirements::fleet::Fleet;
use crate::support::requirements::link_world::LinkWorld;
use crate::support::requirements::runners_steps::captured;

pub const CLIENT_ROLE: &str = "client";
const NOT_LET_IN: &str = "cannot prove who let it in";
const RUNNER_START_TIME: Duration = Duration::from_secs(5);
const REACHING_ATTEMPTS: u32 = 60;
const REACHING_PAUSE: Duration = Duration::from_millis(500);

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

fn read_refusal(
    fleet: &mut Fleet,
    machine_name: &str,
) -> Result<String, String> {
    for _attempt in 0..REACHING_ATTEMPTS {
        let status = fleet
            .run_on_machine(machine_name, &json!({ "command": "status" }));
        match status {
            Err(refusal) => return Ok(refusal),
            Ok(view) if view["server_reachable"] == true => {
                return Ok(format!("no refusal, only {view}"));
            }
            Ok(_answer_from_its_own_files) => sleep(REACHING_PAUSE),
        }
    }
    Err(format!("{machine_name} did not reach the restarted server"))
}

fn check_no_runner_work(
    world: &mut LinkWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let machine_name = captured(captures, 0)?;
    let fleet = world.fleet()?;
    let refusal = read_refusal(fleet, &machine_name)?;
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
