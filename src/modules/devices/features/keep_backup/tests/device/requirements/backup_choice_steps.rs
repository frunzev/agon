use std::thread;
use std::time::Duration;

use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;
use serde_json::json;

use crate::support::requirements::backups_world::{
    BACKUP_STANDING, BackupsWorld,
};
use crate::support::requirements::runners_steps::captured;

const OTHER_MACHINE_NAME: &str = "mini";
const TURN_ON_COMMAND: &str = "request_server_backup";
const TURN_OFF_COMMAND: &str = "withdraw_server_backup";
const NO_STANDING: &str = "none";
const COPY_PAUSE: Duration = Duration::from_secs(10);

fn send_backup_choice(
    world: &BackupsWorld,
    command_name: &str,
    machine_name: &str,
) -> Result<(), String> {
    let machine = world.machine(machine_name)?;
    let device_id = machine.read_device_id()?;
    world.host()?.run(&json!({
        "command": command_name,
        "device_id": device_id,
    }))?;
    machine.read_status()?;
    Ok(())
}

fn turn_on_backups(
    world: &mut BackupsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    world.start_observing();
    let machine_name = captured(captures, 0)?;
    world.pair_unless_paired(&machine_name)?;
    send_backup_choice(world, TURN_ON_COMMAND, &machine_name)
}

fn turn_on_backups_only_for(
    world: &mut BackupsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let machine_name = captured(captures, 0)?;
    world.pair(OTHER_MACHINE_NAME)?;
    world.pair_unless_paired(&machine_name)?;
    send_backup_choice(world, TURN_ON_COMMAND, &machine_name)?;
    world.wait_for_same_copy(&machine_name)
}

fn turn_off_backups(
    world: &mut BackupsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    world.start_observing();
    let machine_name = captured(captures, 0)?;
    send_backup_choice(world, TURN_OFF_COMMAND, &machine_name)
}

fn keep_or_check_backup(
    world: &mut BackupsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let machine_name = captured(captures, 0)?;
    if !world.is_observing() {
        world.host_unless_hosted()?;
        return world.start_backup_on(&machine_name);
    }
    world.wait_for_standing(&machine_name, BACKUP_STANDING)?;
    world.wait_for_same_copy(&machine_name)
}

fn check_holds_no_copy(
    world: &BackupsWorld,
    machine_name: &str,
) -> Result<(), String> {
    world.wait_for_standing(machine_name, NO_STANDING)?;
    if world.machine(machine_name)?.holds_server_data() {
        return Err(format!("{machine_name} holds a copy"));
    }
    Ok(())
}

fn check_copy_deleted(
    world: &mut BackupsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    check_holds_no_copy(world, &captured(captures, 0)?)
}

fn check_never_got_a_copy(
    world: &mut BackupsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    thread::sleep(COPY_PAUSE);
    check_holds_no_copy(world, &captured(captures, 0)?)
}

pub const BACKUP_CHOICE_STEPS: &[StepDefinition<BackupsWorld>] = &[
    StepDefinition {
        pattern: "the user turns on backups for {string}",
        handler: turn_on_backups,
    },
    StepDefinition {
        pattern: "the user turned on backups only for {string}",
        handler: turn_on_backups_only_for,
    },
    StepDefinition {
        pattern: "the user turns off backups for {string}",
        handler: turn_off_backups,
    },
    StepDefinition {
        pattern: "{string} keeps a backup of the app server",
        handler: keep_or_check_backup,
    },
    StepDefinition {
        pattern: "{string} deletes its copy",
        handler: check_copy_deleted,
    },
    StepDefinition {
        pattern: "{string} holds no copy of the app server data",
        handler: check_never_got_a_copy,
    },
];
