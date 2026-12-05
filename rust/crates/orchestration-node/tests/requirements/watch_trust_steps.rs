use std::time::Duration;

use orchestration_p2p::peer_address::add_same_machine_addresses;
use orchestration_p2p::peer_configuration::RelayChoice;
use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;
use serde_json::{Value, json};

use crate::fleet::Fleet;
use crate::fleet_work::{CLAIM_LIMIT, show_run};
use crate::link_endpoints::{bind_peer_endpoint, draw_endpoint_secret};
use crate::link_steps::require_name;
use crate::link_world::{ConnectionOutcome, LinkWorld};
use crate::runners_steps::captured;
use crate::trust_world::PairingAttempt;
use crate::waiting::wait_for;
use crate::watched_runs::{
    WatchOutcome, WatchedRun, ask_to_watch, find_device_id,
    find_runner_address, plan_watched_step, read_watch_reply, read_watch_view,
    start_run_on,
};

const EARLIER_TASK_TITLE: &str = "Earlier work";
const LINKED_TASK_TITLE: &str = "Linked work";
const OTHER_MACHINE_NAME: &str = "other-machine";
const CLIENT_ROLE: &str = "client";
const UNTRUSTED_REFUSAL: &str = "not a trusted client";
const DIRECT_LINK: &str = "direct";
const UNREACHABLE_LINK: &str = "unreachable";
const LINK_CUT_LIMIT: Duration = Duration::from_secs(30);

fn link_client_to_runner(
    world: &mut LinkWorld,
    captures: &StepCaptures,
    title: &str,
) -> Result<WatchedRun, String> {
    let client_name = captured(captures, 0)?;
    let runner_name = captured(captures, 1)?;
    world.client_name = Some(client_name.clone());
    let fleet = world.fleet()?;
    let step = plan_watched_step();
    let watched = start_run_on(fleet, &runner_name, title, step)?;
    let watching = read_watch_view(fleet.run(&watched.watch_command()));
    if let WatchOutcome::Refused(refusal) = watching {
        return Err(format!("{client_name} could not link: {refusal}"));
    }
    Ok(watched)
}

fn connect_earlier(
    world: &mut LinkWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let watched = link_client_to_runner(world, captures, EARLIER_TASK_TITLE)?;
    let stop = json!({
        "command": "stop_watching_run",
        "run_id": watched.run_id,
    });
    world.fleet()?.run(&stop)?;
    world.trust.watched_run = Some(watched);
    Ok(())
}

fn connect_with_other_key(
    world: &mut LinkWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let client_name = world.client_name.clone().unwrap_or_default();
    require_name(&captured(captures, 0)?, &client_name)?;
    let watched = world.trust.watched_run.clone();
    let watched = watched.ok_or("no earlier connection was made")?;
    let fleet = world.fleet()?;
    let device_id = fleet.runner(&watched.runner_name)?.device_id.clone();
    let runner_address = find_runner_address(fleet, &device_id)?;
    let runner_address = add_same_machine_addresses(runner_address);
    let run_id = watched.read_run_id()?;

    let runtime = world.runtime_handle()?;
    let watch_outcome = runtime.block_on(async {
        let other_secret = draw_endpoint_secret()?;
        let other_machine =
            bind_peer_endpoint(other_secret, RelayChoice::Disabled).await?;
        ask_to_watch(&other_machine, &runner_address, run_id).await
    });
    world.outcome = Some(read_watch_reply(watch_outcome));
    Ok(())
}

fn check_runner_refuses(
    world: &mut LinkWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let watched = world.trust.watched_run.as_ref();
    let watched = watched.ok_or("no runner was connected")?;
    require_name(&captured(captures, 0)?, &watched.runner_name)?;
    match &world.outcome {
        Some(ConnectionOutcome::Refused(reason))
            if reason.contains(UNTRUSTED_REFUSAL) =>
        {
            Ok(())
        }
        outcome => Err(format!("the connection ended as {outcome:?}")),
    }
}

fn read_server_link(fleet: &Fleet, run_id: &str) -> Result<Value, String> {
    let run = show_run(fleet, run_id)?;
    Ok(run["link"].clone())
}

fn link_client(
    world: &mut LinkWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let watched = link_client_to_runner(world, captures, LINKED_TASK_TITLE)?;
    let fleet = world.fleet()?;
    wait_for(CLAIM_LIMIT, "the runner to report the link", || {
        let link = read_server_link(fleet, &watched.run_id)?;
        Ok((link == DIRECT_LINK).then_some(()))
    })?;
    world.trust.watched_run = Some(watched);
    Ok(())
}

fn revoke_from_other_machine(
    world: &mut LinkWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let client_name = captured(captures, 0)?;
    require_name(
        &client_name,
        &world.client_name.clone().unwrap_or_default(),
    )?;
    let fleet = world.fleet()?;
    fleet.pair_machine(OTHER_MACHINE_NAME, CLIENT_ROLE)?;
    let device_id = find_device_id(fleet, &client_name)?;
    let revoke = json!({ "command": "revoke_device", "device_id": device_id });
    fleet.run_on_machine(OTHER_MACHINE_NAME, &revoke)?;
    Ok(())
}

fn is_link_cut(fleet: &mut Fleet, run_id: &str) -> Result<bool, String> {
    let show = json!({ "command": "show_run", "run_id": run_id });
    let shown = fleet.run_on_machine(OTHER_MACHINE_NAME, &show)?;
    let run = &shown["run"];
    Ok(run["link"] == UNREACHABLE_LINK && !run["link_lost_at"].is_null())
}

fn check_link_closed(
    world: &mut LinkWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let watched = world.trust.watched_run.clone();
    let watched = watched.ok_or("no client was linked")?;
    require_name(&captured(captures, 0)?, &watched.runner_name)?;
    let client_name = world.client_name.clone().unwrap_or_default();
    require_name(&captured(captures, 1)?, &client_name)?;
    let fleet = world.fleet()?;
    wait_for(LINK_CUT_LIMIT, "the runner to close the link", || {
        Ok(is_link_cut(fleet, &watched.run_id)?.then_some(()))
    })
}

fn note_plain_file_key(
    world: &mut LinkWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    world.trust.plain_file_machine = Some(captured(captures, 0)?);
    world.fleet().map(|_fleet| ())
}

fn ask_to_pair(
    world: &mut LinkWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let machine_name = captured(captures, 0)?;
    let noted = world.trust.plain_file_machine.clone().unwrap_or_default();
    require_name(&machine_name, &noted)?;
    let outcome = world.fleet()?.pair_runner(&machine_name);
    world.trust.pairing_attempt = Some(PairingAttempt {
        machine_name,
        outcome,
    });
    Ok(())
}

fn check_pairing_refused(
    world: &mut LinkWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let attempt = world.trust.pairing_attempt.as_ref();
    let attempt = attempt.ok_or("no machine asked to pair")?;
    match &attempt.outcome {
        Err(_refusal) => Ok(()),
        Ok(()) => Err(format!(
            "{} was paired with its key in a plain file",
            attempt.machine_name
        )),
    }
}

pub const WATCH_TRUST_STEPS: &[StepDefinition<LinkWorld>] = &[
    StepDefinition {
        pattern: "{string} connected to {string} yesterday",
        handler: connect_earlier,
    },
    StepDefinition {
        pattern: "a machine with another key connects as {string} today",
        handler: connect_with_other_key,
    },
    StepDefinition {
        pattern: "{string} refuses the connection",
        handler: check_runner_refuses,
    },
    StepDefinition {
        pattern: "the client {string} is linked to the runner {string}",
        handler: link_client,
    },
    StepDefinition {
        pattern: "the user revokes {string} from another machine",
        handler: revoke_from_other_machine,
    },
    StepDefinition {
        pattern: "{string} closes its link to {string}",
        handler: check_link_closed,
    },
    StepDefinition {
        pattern: "the machine {string} keeps its key in a plain file",
        handler: note_plain_file_key,
    },
    StepDefinition {
        pattern: "{string} asks to pair",
        handler: ask_to_pair,
    },
    StepDefinition {
        pattern: "the pairing is refused",
        handler: check_pairing_refused,
    },
];
