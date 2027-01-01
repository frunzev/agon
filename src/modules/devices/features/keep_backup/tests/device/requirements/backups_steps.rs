use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::{
    StepDefinition, run_tagged_scenarios,
};
use orchestration_requirements::step_pattern::StepCaptures;
use serde_json::json;

use super::backup_choice_steps::BACKUP_CHOICE_STEPS;
use super::backup_file_steps::BACKUP_FILE_STEPS;
use super::backup_refusal_steps::BACKUP_REFUSAL_STEPS;
use super::backup_workspace_steps::BACKUP_WORKSPACE_STEPS;
use super::hacked_server_steps::HACKED_SERVER_STEPS;
use super::helper_device_steps::HELPER_DEVICE_STEPS;
use super::left_out_backup_steps::LEFT_OUT_BACKUP_STEPS;
use super::old_copy_steps::OLD_COPY_STEPS;
use super::removed_server_steps::REMOVED_SERVER_STEPS;
use super::returned_work_steps::RETURNED_WORK_STEPS;
use super::returning_device_steps::RETURNING_DEVICE_STEPS;
use super::rewritten_log_steps::REWRITTEN_LOG_STEPS;
use super::running_server_steps::RUNNING_SERVER_STEPS;
use crate::support::error_description::describe;
use crate::support::requirements::backup_approval_steps::BACKUP_APPROVAL_STEPS;
use crate::support::requirements::backup_runner_steps::BACKUP_RUNNER_STEPS;
use crate::support::requirements::backups_world::{
    ACTIVE_STANDING, BackupsWorld,
};
pub use crate::support::requirements::bound_features::BACKUPS_FEATURE;
use crate::support::requirements::bound_features::{
    SERVER_TAG, load_bound_rules,
};
use crate::support::requirements::hidden_name_steps::HIDDEN_NAME_STEPS;
use crate::support::requirements::machine_communication_steps::join_step_tables;
use crate::support::requirements::runners_steps::captured;

fn host_app_server(
    world: &mut BackupsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    world.host_on(&captured(captures, 0)?)
}

fn host_app_server_with_task(
    world: &mut BackupsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    world.host_on(&captured(captures, 0)?)?;
    world.save_task(&captured(captures, 1)?)?;
    Ok(())
}

fn keep_backup(
    world: &mut BackupsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    world.start_backup_on(&captured(captures, 0)?)
}

fn keep_two_backups(
    world: &mut BackupsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    world.start_backup_on(&captured(captures, 0)?)?;
    world.start_backup_on(&captured(captures, 1)?)
}

fn keep_backup_of_named_host(
    world: &mut BackupsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    world.host_on(&captured(captures, 1)?)?;
    world.start_backup_on(&captured(captures, 0)?)
}

fn save_task(
    world: &mut BackupsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    world.start_observing();
    world.save_task(&captured(captures, 0)?)?;
    Ok(())
}

fn check_backups_hold_task(
    world: &mut BackupsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let title = captured(captures, 2)?;
    world.wait_for_task_on(&captured(captures, 0)?, &title)?;
    world.wait_for_task_on(&captured(captures, 1)?, &title)
}

fn stop_answering(
    world: &mut BackupsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    world.start_observing();
    world.machine_mut(&captured(captures, 0)?)?.stop();
    Ok(())
}

fn check_becomes_active(
    world: &mut BackupsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    world.wait_for_standing(&captured(captures, 0)?, ACTIVE_STANDING)
}

fn check_server_holds_task(
    world: &mut BackupsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let title = captured(captures, 1)?;
    world.wait_for_task_on(&captured(captures, 0)?, &title)
}

fn revoke_machine(
    world: &mut BackupsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let revocation = json!({ "command": "revoke_device" });
    world.change_machine(&captured(captures, 0)?, revocation)?;
    Ok(())
}

pub const BACKUP_COPY_STEPS: &[StepDefinition<BackupsWorld>] = &[
    StepDefinition {
        pattern: "{string} hosts the app server",
        handler: host_app_server,
    },
    StepDefinition {
        pattern: "{string} hosts the app server holding the task {string}",
        handler: host_app_server_with_task,
    },
    StepDefinition {
        pattern: "{string} keeps a backup of it",
        handler: keep_backup,
    },
    StepDefinition {
        pattern: "{string} and {string} keep backups of it",
        handler: keep_two_backups,
    },
    StepDefinition {
        pattern: "{string} keeps a backup of the app server on {string}",
        handler: keep_backup_of_named_host,
    },
    StepDefinition {
        pattern: "the user saves the task {string}",
        handler: save_task,
    },
    StepDefinition {
        pattern: "the backups on {string} and {string} hold {string}",
        handler: check_backups_hold_task,
    },
    StepDefinition {
        pattern: "{string} stops answering",
        handler: stop_answering,
    },
    StepDefinition {
        pattern: "{string} becomes the active app server",
        handler: check_becomes_active,
    },
    StepDefinition {
        pattern: "the app server on {string} holds {string}",
        handler: check_server_holds_task,
    },
    StepDefinition {
        pattern: "the user revokes {string}",
        handler: revoke_machine,
    },
];

pub fn list_backup_steps() -> Vec<StepDefinition<BackupsWorld>> {
    join_step_tables(&[
        BACKUP_COPY_STEPS,
        BACKUP_REFUSAL_STEPS,
        BACKUP_APPROVAL_STEPS,
        BACKUP_CHOICE_STEPS,
        BACKUP_FILE_STEPS,
        BACKUP_RUNNER_STEPS,
        BACKUP_WORKSPACE_STEPS,
        HIDDEN_NAME_STEPS,
        OLD_COPY_STEPS,
        REMOVED_SERVER_STEPS,
        RETURNED_WORK_STEPS,
        RETURNING_DEVICE_STEPS,
        REWRITTEN_LOG_STEPS,
        HACKED_SERVER_STEPS,
        HELPER_DEVICE_STEPS,
        LEFT_OUT_BACKUP_STEPS,
        RUNNING_SERVER_STEPS,
    ])
}

#[test]
fn backups_server_scenarios_pass() -> Result<(), String> {
    let feature = load_bound_rules(BACKUPS_FEATURE)?;
    let steps = list_backup_steps();
    run_tagged_scenarios(&feature, SERVER_TAG, &steps, BackupsWorld::default)
        .map_err(describe)
}
