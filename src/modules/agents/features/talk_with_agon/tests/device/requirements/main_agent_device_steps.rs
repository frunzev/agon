use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;
use serde_json::{Value, json};

use crate::support::json_text::read_text;
use crate::support::requirements::fleet_text::{CHAT_OF_RUN, list_texts_in};
use crate::support::requirements::fleet_work::show_run;
use crate::support::requirements::lying_server_steps::CLIENT_ROLE;
use crate::support::requirements::main_agent_world::MainAgentWorld;
use crate::support::requirements::runners_steps::captured;

const OUTSIDER_MESSAGE: &str = "what is running?";

fn create_two_workspaces(
    world: &mut MainAgentWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    for position in [0, 1] {
        world.find_or_create_place(&captured(captures, position)?)?;
    }
    Ok(())
}

fn pair_into_one_workspace(
    world: &mut MainAgentWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let device_name = captured(captures, 0)?;
    let place = world.find_or_create_place(&captured(captures, 1)?)?;
    let fleet = world.fleet()?;
    fleet.pair_machine_into(&device_name, CLIENT_ROLE, &place.workspace_id)
}

fn pair_into_every_workspace(
    world: &mut MainAgentWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let device_name = captured(captures, 0)?;
    let fleet = world.fleet()?;
    fleet.pair_machine(&device_name, CLIENT_ROLE)?;
    let device_id = &fleet.runner(&device_name)?.device_id;
    let workspaces = fleet.run(&json!({ "command": "list_workspaces" }))?;
    for entry in workspaces.as_array().into_iter().flatten() {
        let workspace_id = read_text(entry, "/workspace/id")?;
        if workspace_id == fleet.workspace_id {
            continue;
        }
        fleet.run(&json!({
            "command": "add_device_to_workspace",
            "workspace_id": workspace_id,
            "device_id": device_id,
        }))?;
    }
    fleet.run_on_machine(&device_name, &json!({ "command": "status" }))?;
    Ok(())
}

fn write_on_the_computer(
    world: &mut MainAgentWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let message = captured(captures, 0)?;
    let place = world.find_or_create_place(&captured(captures, 1)?)?;
    let agon_chat = world.fleet()?.run(&json!({
        "command": "start_agon_chat",
        "workspace_id": place.workspace_id,
        "message": message,
    }))?;
    world.agon_chat = Some(agon_chat);
    Ok(())
}

fn find_chat_on(
    world: &mut MainAgentWorld,
    device_name: &str,
) -> Result<Value, String> {
    let find_chat = json!({ "command": "find_agon_chat" });
    world.fleet()?.run_on_machine(device_name, &find_chat)
}

fn send_message_from(
    world: &mut MainAgentWorld,
    device_name: &str,
    agon_chat: &Value,
    message: &str,
) -> Result<Value, String> {
    let send_message = json!({
        "command": "send_chat_message",
        "workspace_id": agon_chat["workspace_id"],
        "run_id": agon_chat["run_id"],
        "text": message,
    });
    world.fleet()?.run_on_machine(device_name, &send_message)
}

fn open_agon_on_device(
    world: &mut MainAgentWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let device_name = captured(captures, 0)?;
    world.opened_chat = Some(find_chat_on(world, &device_name)?);
    Ok(())
}

fn write_on_device(
    world: &mut MainAgentWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let message = captured(captures, 0)?;
    let device_name = captured(captures, 1)?;
    let agon_chat = find_chat_on(world, &device_name)?;
    send_message_from(world, &device_name, &agon_chat, &message)?;
    Ok(())
}

fn check_chat_on_device(
    world: &mut MainAgentWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let device_name = captured(captures, 0)?;
    let first_message = captured(captures, 1)?;
    let later_message = captured(captures, 2)?;
    let agon_chat = find_chat_on(world, &device_name)?;
    let show_chat = json!({
        "command": "show_run",
        "run_id": agon_chat["run_id"],
    });
    let shown = world.fleet()?.run_on_machine(&device_name, &show_chat)?;
    let later_messages = list_texts_in(&shown["run"], CHAT_OF_RUN);
    let shows_both = agon_chat["first_message"] == first_message
        && later_messages.contains(&later_message);
    if shows_both {
        return Ok(());
    }
    Err(format!(
        "{device_name} shows {agon_chat}, {later_messages:?}"
    ))
}

fn check_opened_chat_is_empty(
    world: &mut MainAgentWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let device_name = captured(captures, 0)?;
    let opened_chat = world.opened_chat.as_ref();
    let opened_chat = opened_chat.ok_or("Agon was not opened")?;
    if opened_chat.is_null() {
        return Ok(());
    }
    Err(format!("{device_name} shows {opened_chat}"))
}

fn check_writing_is_refused(
    world: &mut MainAgentWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let device_name = captured(captures, 0)?;
    let agon_chat = world.agon_chat.clone();
    let agon_chat = agon_chat.ok_or("nobody wrote to Agon")?;
    let sent =
        send_message_from(world, &device_name, &agon_chat, OUTSIDER_MESSAGE);
    let run_id = read_text(&agon_chat, "/run_id")?;
    let run = show_run(world.fleet()?, &run_id)?;
    let later_messages = list_texts_in(&run, CHAT_OF_RUN);
    if sent.is_err() && later_messages.is_empty() {
        return Ok(());
    }
    Err(format!("{device_name} wrote {later_messages:?}: {sent:?}"))
}

pub const DEVICE_STEPS: &[StepDefinition<MainAgentWorld>] = &[
    StepDefinition {
        pattern: "the user has the workspaces {string} and {string}",
        handler: create_two_workspaces,
    },
    StepDefinition {
        pattern: "{string} is in all workspaces of the user",
        handler: pair_into_every_workspace,
    },
    StepDefinition {
        pattern: "{string} is only in the workspace {string}",
        handler: pair_into_one_workspace,
    },
    StepDefinition {
        pattern: "the user wrote {string} to Agon in {string}",
        handler: write_on_the_computer,
    },
    StepDefinition {
        pattern: "the user opens Agon on {string}",
        handler: open_agon_on_device,
    },
    StepDefinition {
        pattern: "the user writes {string} to Agon on {string}",
        handler: write_on_device,
    },
    StepDefinition {
        pattern: "the chat with Agon on {string} shows {string} and {string}",
        handler: check_chat_on_device,
    },
    StepDefinition {
        pattern: "the chat with Agon on {string} is empty",
        handler: check_opened_chat_is_empty,
    },
    StepDefinition {
        pattern: "{string} cannot write into the chat of the computer",
        handler: check_writing_is_refused,
    },
];
