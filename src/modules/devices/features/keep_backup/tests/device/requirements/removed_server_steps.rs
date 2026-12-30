use std::thread;
use std::time::Duration;

use agon_modules::devices::{ServerTerm, sign_server_term};
use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;
use serde_json::{Value, json};

use crate::support::error_description::describe;
use crate::support::requirements::backups_world::{
    ACTIVE_STANDING, BackupsWorld,
};
use crate::support::requirements::runners_steps::captured;

const OTHER_BACKUP: &str = "third-machine";
const TERM_LEAD: u64 = 10;
const CLAIMING_PERIOD: Duration = Duration::from_secs(20);

fn revoke_app_server_after_takeover(
    world: &mut BackupsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let removed_name = captured(captures, 0)?;
    let next_name = captured(captures, 1)?;
    world.host_on(&removed_name)?;
    world.start_backup_on(&next_name)?;
    world.start_backup_on(OTHER_BACKUP)?;
    let removed_id = world.machine(&removed_name)?.read_device_id()?;
    world.machine_mut(&removed_name)?.stop();
    world.wait_for_standing(&next_name, ACTIVE_STANDING)?;
    world.move_host_to(&next_name)?;

    world.host()?.run(&json!({
        "command": "revoke_device",
        "device_id": removed_id,
    }))?;
    world.wait_for_same_copy(OTHER_BACKUP)
}

fn claim_app_server(
    world: &mut BackupsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    world.start_observing();
    let machine = world.machine_mut(&captured(captures, 0)?)?;
    let mut server_data = machine.read_server_data()?;
    let own_term = read_term(&server_data)?;
    let claimed_term = sign_server_term(
        &machine.read_identity()?,
        own_term.number + TERM_LEAD,
        own_term.server_id,
    );
    server_data["server_group"]["term"] =
        serde_json::to_value(claimed_term).map_err(describe)?;
    machine.write_server_data(&server_data)?;
    machine.start_again()?;
    thread::sleep(CLAIMING_PERIOD);
    Ok(())
}

fn read_term(server_data: &Value) -> Result<ServerTerm, String> {
    let term = server_data["server_group"]["term"].clone();
    serde_json::from_value(term).map_err(describe)
}

fn check_stays_active(
    world: &mut BackupsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    world.require_standing(&captured(captures, 0)?, ACTIVE_STANDING)
}

fn check_nobody_takes_its_data(
    world: &mut BackupsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let removed_name = captured(captures, 0)?;
    let removed = world.machine(&removed_name)?;
    let removed_server_id = read_term(&removed.read_server_data()?)?.server_id;
    let removed_id = removed.read_identity()?.device_id().0;
    for machine_name in [world.host_name()?, OTHER_BACKUP.to_owned()] {
        let copy = world.machine(&machine_name)?.read_server_data()?;
        if read_term(&copy)?.server_id == removed_server_id {
            return Err(format!("{machine_name} follows {removed_name}"));
        }
        if copy["devices"][&removed_id]["revoked"] != true {
            return Err(format!("{machine_name} let {removed_name} back in"));
        }
    }
    Ok(())
}

pub const REMOVED_SERVER_STEPS: &[StepDefinition<BackupsWorld>] = &[
    StepDefinition {
        pattern: "the user revoked {string} and {string} is the app server",
        handler: revoke_app_server_after_takeover,
    },
    StepDefinition {
        pattern: "{string} starts again and claims to be the app server",
        handler: claim_app_server,
    },
    StepDefinition {
        pattern: "{string} stays the app server",
        handler: check_stays_active,
    },
    StepDefinition {
        pattern: "no machine takes data from {string}",
        handler: check_nobody_takes_its_data,
    },
];
