use agon_modules::devices::{NodeConfiguration, PairingCode};
use agon_start_device::node_runtime::NodeRuntime;
use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;
use serde_json::{Value, json};
use tempfile::TempDir;

use crate::support::error_description::describe;
use crate::support::reply_success::read_success;
use crate::support::requirements::communication_world::CommunicationWorld;
use crate::support::requirements::runners_steps::captured;

const JOINING_ROLE: &str = "runner";
const APPROVED_STATE: &str = "approved";
const JOINING_DEVICE_NAME: &str = "new-machine";
const UNENCRYPTED_REFUSAL: &str = "not encrypted";

fn ask_to_join(
    world: &mut CommunicationWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let machine_name = captured(captures, 0)?;
    let pending = world.fleet()?.start_joining(&machine_name, JOINING_ROLE)?;
    world.pending_join = Some(pending);
    Ok(())
}

pub fn is_listed(
    world: &mut CommunicationWorld,
    name: &str,
) -> Result<bool, String> {
    let devices = world.fleet()?.run(&json!({ "command": "list_devices" }))?;
    let listed = devices.as_array().cloned().unwrap_or_default();
    Ok(listed.iter().any(|entry| entry["device"]["name"] == name))
}

fn check_paired_only_after_approval(
    world: &mut CommunicationWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let machine_name = captured(captures, 0)?;
    let approver_name = captured(captures, 1)?;
    if approver_name != world.client_name() {
        return Err(format!("{approver_name} is not the paired client"));
    }
    let mut pending =
        world.pending_join.take().ok_or("nothing asked to join")?;
    let state_before = pending.read_join_state()?;
    if state_before == APPROVED_STATE || is_listed(world, &machine_name)? {
        return Err(format!("{machine_name} is paired before the approval"));
    }

    let fleet = world.fleet()?;
    let workspace_id = fleet.workspace_id.clone();
    fleet.approve_join(pending, &workspace_id)?;
    if !is_listed(world, &machine_name)? {
        return Err(format!("{machine_name} is not paired after approval"));
    }
    Ok(())
}

fn start_app_server(
    world: &mut CommunicationWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    world.fleet().map(|_fleet| ())
}

fn set_server_address(
    world: &mut CommunicationWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let data_folder = TempDir::new().map_err(describe)?;
    let configuration = json!({
        "data_directory": data_folder.path(),
        "machine_identity": { "named": data_folder.path() },
        "identity_store": "file",
        "link_network": "this_computer",
        "runner": "off",
    });
    let device = NodeConfiguration::from_json(&configuration.to_string())
        .and_then(|choices| NodeRuntime::start_on_hardware(&choices, None))
        .map_err(describe)?;
    let joining_code = PairingCode::generate().map_err(describe)?;
    let join = json!({
        "command": "join_with_code",
        "server_address": captured(captures, 0)?,
        "code": joining_code.display(),
        "device_name": JOINING_DEVICE_NAME,
        "role": "client",
    });
    let reply_text = device.handle_command(&join.to_string());
    let reply: Value = serde_json::from_str(&reply_text).map_err(describe)?;
    world.address_outcome = Some(read_success(&reply));
    Ok(())
}

fn check_address_refused_unencrypted(
    world: &mut CommunicationWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    match &world.address_outcome {
        Some(Err(refusal)) if refusal.contains(UNENCRYPTED_REFUSAL) => Ok(()),
        Some(outcome) => Err(format!("the address ended as {outcome:?}")),
        None => Err("no server address was set".to_owned()),
    }
}

pub const NETWORK_TASK_STEPS: &[StepDefinition<CommunicationWorld>] = &[
    StepDefinition {
        pattern: "the machine {string} asks to join with a pairing code",
        handler: ask_to_join,
    },
    StepDefinition {
        pattern: "{string} is not paired until {string} approves it",
        handler: check_paired_only_after_approval,
    },
    StepDefinition {
        pattern: "the app server is on the network {string}",
        handler: start_app_server,
    },
    StepDefinition {
        pattern: "the user sets the server address {string}",
        handler: set_server_address,
    },
    StepDefinition {
        pattern: "the address is refused for not being encrypted",
        handler: check_address_refused_unencrypted,
    },
];
