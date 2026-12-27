use orchestration_node::node_configuration::NodeConfiguration;
use orchestration_node::node_runtime::NodeRuntime;
use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;
use orchestration_security::pairing::PairingCode;
use serde_json::{Value, json};
use tempfile::TempDir;

use crate::communication_world::{CommunicationWorld, StartedTask};
use crate::fleet_text::{describe, read_success};
use crate::fleet_work::{start_workflow_task, wait_for_step_running_on};
use crate::live_log::{describe_live_line, wait_for_live_line};
use crate::runners_steps::captured;
use crate::secure_request_steps::{pair_client, pair_runner};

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

fn is_listed(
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

fn start_task_on_runner(
    world: &mut CommunicationWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let title = captured(captures, 0)?;
    let runner_name = captured(captures, 1)?;
    world.fleet()?.runner(&runner_name)?;
    let step = world.plan_step();
    let run_id = start_workflow_task(
        world.fleet()?,
        &title,
        std::slice::from_ref(&step),
    )?;
    world.started_task = Some(StartedTask {
        title,
        run_id,
        step,
    });
    Ok(())
}

fn check_runner_runs_task(
    world: &mut CommunicationWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let runner_name = captured(captures, 0)?;
    let task = world.started_task(&captured(captures, 1)?)?;
    let run_id = task.run_id.clone();
    let step_name = task.step.name.clone();
    let fleet = world.fleet()?;
    let device_id = fleet.runner(&runner_name)?.device_id.clone();
    wait_for_step_running_on(fleet, &run_id, &step_name, &device_id)
}

fn check_client_shows_live_log(
    world: &mut CommunicationWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let client_name = captured(captures, 0)?;
    if client_name != world.client_name() {
        return Err(format!("{client_name} is not the client"));
    }
    let title = captured(captures, 1)?;
    let task = world.started_task(&title)?;
    let run_id = task.run_id.clone();
    let agent_key = task.step.agent_key.clone();
    let line_text = describe_live_line(&title);
    let fleet = world.fleet()?;
    wait_for_live_line(fleet, &run_id, &agent_key, &line_text)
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
        pattern: "the client {string} is on the network {string}",
        handler: pair_client,
    },
    StepDefinition {
        pattern: "the runner {string} is on the network {string}",
        handler: pair_runner,
    },
    StepDefinition {
        pattern: "the user starts the task {string} on {string}",
        handler: start_task_on_runner,
    },
    StepDefinition {
        pattern: "{string} runs {string}",
        handler: check_runner_runs_task,
    },
    StepDefinition {
        pattern: "{string} shows the live log of {string}",
        handler: check_client_shows_live_log,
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
