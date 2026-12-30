use std::thread;
use std::time::Duration;

use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;
use serde_json::json;

use crate::support::requirements::backup_machines::{
    BackupMachine, TAKEOVER_SECONDS,
};
use crate::support::requirements::backups_world::{
    BACKUP_STANDING, BackupsWorld,
};
use crate::support::requirements::runners_steps::captured;
use crate::support::waiting::wait_for;

const QUESTION_LIMIT: Duration = Duration::from_secs(60);
const STAYING_PERIOD: Duration = Duration::from_secs(TAKEOVER_SECONDS + 12);
const MISSED_COPY_LIMIT: Duration = Duration::from_secs(60);
const MISSED_TASK_TITLE: &str = "Saved while the backup was full";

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

fn wait_for_question(machine: &BackupMachine) -> Result<(), String> {
    wait_for(QUESTION_LIMIT, "the question about the old copy", || {
        let is_asking = is_asking_about_its_copy(machine)?;
        Ok(is_asking.then_some(()))
    })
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

    wait_for_question(world.machine(&machine_name)?)
}

fn miss_newest_change(
    world: &mut BackupsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    world.start_observing();
    let backup = world.machine(&captured(captures, 0)?)?;
    backup.prevent_saving_copies()?;
    world.save_task(MISSED_TASK_TITLE)?;

    let host = world.machine(&captured(captures, 1)?)?;
    let first_request = host.read_latest_copy_request()?;
    wait_for(MISSED_COPY_LIMIT, "the backup to ask again", || {
        let is_asking_again =
            host.read_latest_copy_request()? != first_request;
        Ok(is_asking_again.then_some(()))
    })
}

fn check_asks_first(
    world: &mut BackupsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    wait_for_question(world.machine(&captured(captures, 0)?)?)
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

fn check_opens_after_a_restart(
    world: &mut BackupsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let machine_name = captured(captures, 0)?;
    let machine = world.machine_mut(&machine_name)?;
    machine.stop();
    machine.start_again()?;

    let status = machine.read_status()?;
    if status["server_reachable"] != true {
        return Err(format!("the app does not open on {machine_name}"));
    }
    Ok(())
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
        pattern: "{string} cannot save the newest change from {string}",
        handler: miss_newest_change,
    },
    StepDefinition {
        pattern: "{string} asks before it uses its copy",
        handler: check_asks_first,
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
    StepDefinition {
        pattern: "the app opens on {string} when it starts again",
        handler: check_opens_after_a_restart,
    },
];
