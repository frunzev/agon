use std::fs;
use std::path::Path;

use agon_shared::clock::Clock;
use agon_shared::encryption::{DeviceIdentity, SEALED_TEXT_PREFIX};
use chrono::TimeDelta;
use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;
use serde_json::json;

use crate::support::error_description::describe;
use crate::support::requirements::communication_world::CommunicationWorld;
use crate::support::requirements::fleet_text::contains_text;
use crate::support::requirements::fleet_work::{
    CLAIM_LIMIT, create_workflow_task,
};
use crate::support::requirements::runners_steps::captured;
use crate::support::requirements::signed_calls::{
    CLAIMING_METHOD, NEXT_RUN_PATH, READING_METHOD, TASK_LIST_PATH, send_call,
    sign_call,
};
use crate::support::waiting::wait_for;

fn pair_client(
    world: &mut CommunicationWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    world.client_name = Some(captured(captures, 0)?);
    world.fleet().map(|_fleet| ())
}

fn save_task_with_details(
    world: &mut CommunicationWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let title = captured(captures, 0)?;
    let details = captured(captures, 1)?;
    let step = world.plan_step();
    let fleet = world.fleet()?;
    let task_id = create_workflow_task(fleet, &title, &details, &[step])?;
    world.saved_task_id = Some(task_id);
    Ok(())
}

fn check_details_sealed(
    world: &mut CommunicationWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let task_id = world.saved_task_id.clone().ok_or("no task was saved")?;
    let stored_state = world.fleet()?.server.read_stored_state()?;
    let stored_task = stored_state
        .tasks
        .values()
        .find(|task| task.id.0.to_string() == task_id)
        .ok_or("the app server holds no such task")?;
    if !stored_task.details.starts_with(SEALED_TEXT_PREFIX) {
        return Err(format!("the details are {}", stored_task.details));
    }
    Ok(())
}

fn collect_stored_bytes(folder: &Path) -> Result<Vec<u8>, String> {
    let mut stored_bytes = Vec::new();
    for entry in fs::read_dir(folder).map_err(describe)? {
        let path = entry.map_err(describe)?.path();
        if path.is_dir() {
            stored_bytes.extend(collect_stored_bytes(&path)?);
        } else {
            stored_bytes.extend(fs::read(&path).map_err(describe)?);
        }
    }
    Ok(stored_bytes)
}

fn check_data_lacks_text(
    world: &mut CommunicationWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let text = captured(captures, 0)?;
    let data_folder = world.fleet()?.server.data_folder().to_path_buf();
    let stored_bytes = wait_for(CLAIM_LIMIT, "a read between saves", || {
        Ok(collect_stored_bytes(&data_folder).ok())
    })?;
    if contains_text(&stored_bytes, &text) {
        return Err(format!("the app server data contains {text}"));
    }
    Ok(())
}

fn note_unpaired_machine(
    world: &mut CommunicationWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let identity = DeviceIdentity::generate().map_err(describe)?;
    world
        .unpaired_machines
        .insert(captured(captures, 0)?, identity);
    Ok(())
}

fn send_signed(
    world: &mut CommunicationWorld,
    identity: &DeviceIdentity,
    method: &'static str,
    path: &'static str,
) -> Result<(), String> {
    let signed_at = world.server_clock.now();
    let call = sign_call(identity, method, path, signed_at)?;
    let server_address = world.fleet()?.server.address.clone();
    world.last_answer = Some(send_call(&server_address, &call)?);
    world.sent_call = Some(call);
    Ok(())
}

fn send_signed_by_named(
    world: &mut CommunicationWorld,
    captures: &StepCaptures,
    method: &'static str,
    path: &'static str,
) -> Result<(), String> {
    let identity = world.identity_of(&captured(captures, 0)?)?;
    send_signed(world, &identity, method, path)
}

fn ask_for_task_list(
    world: &mut CommunicationWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    send_signed_by_named(world, captures, READING_METHOD, TASK_LIST_PATH)
}

fn ask_for_next_run(
    world: &mut CommunicationWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    send_signed_by_named(world, captures, CLAIMING_METHOD, NEXT_RUN_PATH)
}

fn check_refused_with(
    world: &mut CommunicationWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let refusal = captured(captures, 0)?;
    let answer = world.answer()?;
    if !answer.is_refused() || answer.message != refusal {
        return Err(format!("the server answered {answer:?}"));
    }
    Ok(())
}

fn check_refused(
    world: &mut CommunicationWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let answer = world.answer()?;
    if !answer.is_refused() {
        return Err(format!("the server answered {answer:?}"));
    }
    Ok(())
}

fn pair_runner(
    world: &mut CommunicationWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    world.fleet()?.pair_runner(&captured(captures, 0)?)
}

fn revoke_machine(
    world: &mut CommunicationWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let machine_name = captured(captures, 0)?;
    let fleet = world.fleet()?;
    let device_id = fleet.runner(&machine_name)?.device_id.clone();
    let revoke = json!({ "command": "revoke_device", "device_id": device_id });
    fleet.run(&revoke).map(|_revoked| ())
}

fn forge_signature(
    world: &mut CommunicationWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let claimed = world.identity_of(&captured(captures, 0)?)?;
    let forger = DeviceIdentity::generate().map_err(describe)?;
    let signed_at = world.server_clock.now();
    let mut call =
        sign_call(&forger, READING_METHOD, TASK_LIST_PATH, signed_at)?;
    call.headers.device_id = claimed.device_id().0;
    let server_address = world.fleet()?.server.address.clone();
    world.last_answer = Some(send_call(&server_address, &call)?);
    Ok(())
}

fn send_request_minutes_ago(
    world: &mut CommunicationWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let client_name = captured(captures, 0)?;
    let minutes = captures.numbers.first().ok_or("no minutes captured")?;
    world.client_name = Some(client_name.clone());
    let identity = world.identity_of(&client_name)?;
    send_signed(world, &identity, READING_METHOD, TASK_LIST_PATH)?;
    let answer = world.answer()?;
    if answer.is_refused() {
        return Err(format!("the first request was refused: {answer:?}"));
    }
    let elapsed = i64::try_from(*minutes).map_err(describe)?;
    world.server_clock.move_forward(TimeDelta::minutes(elapsed));
    Ok(())
}

fn send_same_request_again(
    world: &mut CommunicationWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let call = world.sent_call.clone().ok_or("no request was sent")?;
    let server_address = world.fleet()?.server.address.clone();
    world.last_answer = Some(send_call(&server_address, &call)?);
    Ok(())
}

pub const SECURE_REQUEST_STEPS: &[StepDefinition<CommunicationWorld>] = &[
    StepDefinition {
        pattern: "the client {string} is paired",
        handler: pair_client,
    },
    StepDefinition {
        pattern: "the user saves the task {string} with the details {string}",
        handler: save_task_with_details,
    },
    StepDefinition {
        pattern: "the app server holds the details only as ciphertext",
        handler: check_details_sealed,
    },
    StepDefinition {
        pattern: "the app server data does not contain {string}",
        handler: check_data_lacks_text,
    },
    StepDefinition {
        pattern: "the machine {string} was never paired",
        handler: note_unpaired_machine,
    },
    StepDefinition {
        pattern: "{string} asks the app server for the task list",
        handler: ask_for_task_list,
    },
    StepDefinition {
        pattern: "the request is refused with {string}",
        handler: check_refused_with,
    },
    StepDefinition {
        pattern: "the request is refused",
        handler: check_refused,
    },
    StepDefinition {
        pattern: "the runner {string} is paired",
        handler: pair_runner,
    },
    StepDefinition {
        pattern: "the user revokes {string}",
        handler: revoke_machine,
    },
    StepDefinition {
        pattern: "{string} asks the app server for its next run",
        handler: ask_for_next_run,
    },
    StepDefinition {
        pattern: "a request claiming to be from {string} has a wrong \
                  signature",
        handler: forge_signature,
    },
    StepDefinition {
        pattern: "the client {string} sent a signed request {int} minutes ago",
        handler: send_request_minutes_ago,
    },
    StepDefinition {
        pattern: "the same request is sent again",
        handler: send_same_request_again,
    },
];
