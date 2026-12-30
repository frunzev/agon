use std::thread;
use std::time::Duration;

use chrono::Utc;
use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;
use serde_json::{Value, json};

use crate::support::requirements::backup_machines::TAKEOVER_SECONDS;
use crate::support::requirements::backups_world::{
    ACTIVE_STANDING, BACKUP_STANDING, BackupsWorld,
};
use crate::support::requirements::fleet::Fleet;
use crate::support::requirements::runners_steps::captured;
use crate::support::requirements::signed_calls::{
    TASK_LIST_PATH, send_call, sign_call,
};

const SAVING_METHOD: &str = "POST";
const BACKUP_REFUSAL: &str = "this app server is a backup";
const RUNNER_REFUSAL: &str =
    "only a client device can keep a backup of the app server";
const ALTERED_EVENT: &str = "an altered event";
const LATER_TASK_TITLE: &str = "Saved after the copies ended";
const TAMPERED_TASK_TITLE: &str = "Saved after the log was altered";
const COPY_PAUSE: Duration = Duration::from_secs(10);
const TAKEOVER_PAUSE: Duration = Duration::from_secs(TAKEOVER_SECONDS + 40);

fn send_change_to(
    world: &BackupsWorld,
    machine_name: &str,
) -> Result<String, String> {
    let identity = world.host()?.read_identity()?;
    let call =
        sign_call(&identity, SAVING_METHOD, TASK_LIST_PATH, Utc::now())?;
    let server_address = world.machine(machine_name)?.local_address();
    let answer = send_call(&server_address, &call)?;
    if !answer.is_refused() {
        return Err(format!("the backup answered {answer:?}"));
    }
    Ok(answer.message)
}

fn send_change_to_backup(
    world: &mut BackupsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    world.start_observing();
    let refusal = send_change_to(world, &captured(captures, 0)?)?;
    world.refusal = Some(refusal);
    Ok(())
}

fn check_change_refused_with(
    world: &mut BackupsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let expected_refusal = captured(captures, 0)?;
    let refusal = world.refusal.clone().unwrap_or_default();
    if !refusal.ends_with(&expected_refusal) {
        return Err(format!("the change ended with {refusal}"));
    }
    Ok(())
}

fn alter_first_audit_entry(server_data: &mut Value) -> Result<(), String> {
    let event = server_data
        .pointer_mut("/audit_log/0/event")
        .ok_or("the audit log is empty")?;
    *event = json!(ALTERED_EVENT);
    Ok(())
}

fn receive_tampered_copy(
    world: &mut BackupsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    world.start_observing();
    let machine_name = captured(captures, 0)?;
    let host_name = world.host_name()?;
    let machine = world.machine_mut(&machine_name)?;
    machine.stop();
    world.earlier_copy = Some(machine.read_server_data()?);

    let host = world.machine_mut(&host_name)?;
    host.stop();
    let mut server_data = host.read_server_data()?;
    alter_first_audit_entry(&mut server_data)?;
    host.write_server_data(&server_data)?;
    host.start_again()?;
    world.wait_for_standing(&host_name, ACTIVE_STANDING)?;
    world.save_task(TAMPERED_TASK_TITLE)?;

    world.machine_mut(&machine_name)?.start_again()?;
    thread::sleep(COPY_PAUSE);
    world.wait_for_standing(&machine_name, BACKUP_STANDING)
}

fn check_keeps_earlier_copy(
    world: &mut BackupsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let machine_name = captured(captures, 0)?;
    let copy = world.machine(&machine_name)?.read_server_data()?;
    let earlier_copy =
        world.earlier_copy.as_ref().ok_or("no copy was offered")?;
    if &copy != earlier_copy {
        return Err(format!("{machine_name} changed its copy"));
    }
    Ok(())
}

fn check_receives_no_more_copies(
    world: &mut BackupsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let machine_name = captured(captures, 0)?;
    let later_id = world.save_task(LATER_TASK_TITLE)?;
    thread::sleep(COPY_PAUSE);

    let machine = world.machine(&machine_name)?;
    if !machine.holds_server_data() {
        return Ok(());
    }
    let copy_text = machine.read_server_data()?.to_string();
    if copy_text.contains(&later_id) {
        return Err(format!("{machine_name} received another copy"));
    }
    Ok(())
}

fn check_never_takes_over(
    world: &mut BackupsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let machine_name = captured(captures, 0)?;
    let host_name = world.host_name()?;
    world.machine_mut(&host_name)?.stop();
    thread::sleep(TAKEOVER_PAUSE);

    let refusal = send_change_to(world, &machine_name)?;
    if refusal != BACKUP_REFUSAL {
        return Err(format!("{machine_name} answered {refusal}"));
    }
    Ok(())
}

fn pair_runner(
    world: &mut BackupsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let mut fleet = Fleet::start()?;
    fleet.pair_runner(&captured(captures, 0)?)?;
    world.runner_fleet = Some(fleet);
    Ok(())
}

fn ask_to_keep_backup(
    world: &mut BackupsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    world.start_observing();
    let fleet = world.runner_fleet.as_mut().ok_or("no runner is paired")?;
    let start = json!({ "command": "start_server_backup" });
    match fleet.run_on_machine(&captured(captures, 0)?, &start) {
        Ok(started) => Err(format!("the runner keeps a backup: {started}")),
        Err(refusal) => {
            world.refusal = Some(refusal);
            Ok(())
        }
    }
}

fn check_request_refused(
    world: &mut BackupsWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let refusal = world.refusal.clone().unwrap_or_default();
    if !refusal.contains(RUNNER_REFUSAL) {
        return Err(format!("the request ended with {refusal}"));
    }
    Ok(())
}

pub const BACKUP_REFUSAL_STEPS: &[StepDefinition<BackupsWorld>] = &[
    StepDefinition {
        pattern: "a client sends a change to the backup on {string}",
        handler: send_change_to_backup,
    },
    StepDefinition {
        pattern: "the change is refused with {string}",
        handler: check_change_refused_with,
    },
    StepDefinition {
        pattern: "{string} receives a copy whose audit log was altered",
        handler: receive_tampered_copy,
    },
    StepDefinition {
        pattern: "{string} keeps its previous copy",
        handler: check_keeps_earlier_copy,
    },
    StepDefinition {
        pattern: "{string} receives no more copies",
        handler: check_receives_no_more_copies,
    },
    StepDefinition {
        pattern: "{string} never takes over",
        handler: check_never_takes_over,
    },
    StepDefinition {
        pattern: "the runner {string} is paired",
        handler: pair_runner,
    },
    StepDefinition {
        pattern: "{string} asks to keep a backup",
        handler: ask_to_keep_backup,
    },
    StepDefinition {
        pattern: "the request is refused",
        handler: check_request_refused,
    },
];
