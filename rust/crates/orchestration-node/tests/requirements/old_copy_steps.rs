use std::thread;
use std::time::Duration;

use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;
use serde_json::json;

use crate::backup_machines::{BackupMachine, TAKEOVER_SECONDS};
use crate::backups_world::{BACKUP_STANDING, BackupsWorld};
use crate::runners_steps::captured;
use crate::waiting::wait_for;

const QUESTION_LIMIT: Duration = Duration::from_secs(60);
const STAYING_PERIOD: Duration = Duration::from_secs(TAKEOVER_SECONDS + 12);

fn start_without_app_server(
    world: &mut BackupsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let machine_name = captured(captures, 0)?;
    world.machine_mut(&machine_name)?.stop();
    world.machine_mut(&captured(captures, 1)?)?.stop();
    world.machine_mut(&machine_name)?.start_again()
}

fn wait_without_answer(
    world: &mut BackupsWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    world.host()?;
    world.start_observing();
    thread::sleep(STAYING_PERIOD);
    Ok(())
}

fn check_stays_backup(
    world: &mut BackupsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    world.require_standing(&captured(captures, 0)?, BACKUP_STANDING)
}

fn is_asking_about_its_copy(machine: &BackupMachine) -> Result<bool, String> {
    let health = machine.run(&json!({ "command": "retry_server" }))?;
    Ok(!health["old_copy_saved_at"].is_null())
}

fn ask_about_old_copy(
    world: &mut BackupsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let machine_name = captured(captures, 0)?;
    world.host_unless_hosted()?;
    world.start_backup_on(&machine_name)?;
    let host_name = world.host_name()?;
    world.machine_mut(&machine_name)?.stop();
    world.machine_mut(&host_name)?.stop();
    world.machine_mut(&machine_name)?.start_again()?;

    let machine = world.machine(&machine_name)?;
    wait_for(QUESTION_LIMIT, "the question about the old copy", || {
        let is_asking = is_asking_about_its_copy(machine)?;
        Ok(is_asking.then_some(()))
    })
}

fn choose_old_copy(
    world: &mut BackupsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    world.start_observing();
    let machine = world.machine(&captured(captures, 0)?)?;
    machine.run(&json!({ "command": "take_over_app_server" }))?;
    Ok(())
}

fn start_app_server_again(
    world: &mut BackupsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    world.start_observing();
    world.machine_mut(&captured(captures, 0)?)?.start_again()
}

fn check_no_longer_asks(
    world: &mut BackupsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let machine = world.machine(&captured(captures, 0)?)?;
    wait_for(QUESTION_LIMIT, "the end of the question", || {
        let is_done_asking = !is_asking_about_its_copy(machine)?;
        Ok(is_done_asking.then_some(()))
    })
}

pub const OLD_COPY_STEPS: &[StepDefinition<BackupsWorld>] = &[
    StepDefinition {
        pattern: "{string} has not reached {string} since it started",
        handler: start_without_app_server,
    },
    StepDefinition {
        pattern: "{string} does not answer",
        handler: wait_without_answer,
    },
    StepDefinition {
        pattern: "{string} stays a backup",
        handler: check_stays_backup,
    },
    StepDefinition {
        pattern: "{string} asks whether to use its old copy",
        handler: ask_about_old_copy,
    },
    StepDefinition {
        pattern: "the user chooses to use the copy on {string}",
        handler: choose_old_copy,
    },
    StepDefinition {
        pattern: "{string} starts again",
        handler: start_app_server_again,
    },
    StepDefinition {
        pattern: "{string} no longer asks",
        handler: check_no_longer_asks,
    },
];
