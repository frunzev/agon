use std::time::Duration;

use agon_modules::devices::PeerError;
use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;
use serde_json::{Value, json};

use crate::support::requirements::fleet::Fleet;
use crate::support::requirements::fleet_work::{CLAIM_LIMIT, show_run};
use crate::support::requirements::link_endpoints::open_new_point;
use crate::support::requirements::link_steps::require_name;
use crate::support::requirements::link_world::{ConnectionOutcome, LinkWorld};
use crate::support::requirements::runners_steps::captured;
use crate::support::requirements::scenario_client::require_scenario_client;
use crate::support::requirements::watched_runs::{
    WatchOutcome, WatchedRun, ask_to_watch, find_device_id,
    find_runner_address, plan_watched_step, read_runner_reply,
    read_watch_view, start_run_on,
};
use crate::support::waiting::wait_for;

const EARLIER_TASK_TITLE: &str = "Earlier work";
const LINKED_TASK_TITLE: &str = "Linked work";
const OTHER_MACHINE_NAME: &str = "other-machine";
const CLIENT_ROLE: &str = "client";
pub const LOCAL_NETWORK_LINK: &str = "local_network";
const UNREACHABLE_LINK: &str = "unreachable";
const LINK_CUT_LIMIT: Duration = Duration::from_secs(30);
const OUTAGE_LIMIT: Duration = Duration::from_secs(90);
const ENDED_AT_ONCE: &str = "the live view ended with the app server";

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
    require_scenario_client(world, captures)?;
    let watched = world.trust.watched_run.clone();
    let watched = watched.ok_or("no earlier connection was made")?;
    let fleet = world.fleet()?;
    let device_id = fleet.runner(&watched.runner_name)?.device_id.clone();
    let runner_address = find_runner_address(fleet, &device_id)?;
    let run_id = watched.read_run_id()?;

    let runtime = world.runtime_handle()?;
    let other_machine = open_new_point(&runtime)?;
    let asking = ask_to_watch(&other_machine, &runner_address, run_id);
    let watch_outcome = runtime.block_on(asking);
    world.outcome = Some(read_runner_reply(watch_outcome));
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
    let no_answer = PeerError::Unreachable.to_string();
    match &world.outcome {
        Some(ConnectionOutcome::Refused(reason)) if *reason == no_answer => {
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
        Ok((link == LOCAL_NETWORK_LINK).then_some(()))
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

fn sees_live_view(fleet: &Fleet, watched: &WatchedRun) -> bool {
    let view = read_watch_view(fleet.run(&watched.watch_command()));
    matches!(view, WatchOutcome::Linked)
}

fn lose_app_server(
    world: &mut LinkWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let watched = world.trust.watched_run.clone();
    let watched = watched.ok_or("no client was linked")?;
    let fleet = world.fleet()?;
    fleet.server.stop();
    let sees_view = sees_live_view(fleet, &watched);
    sees_view.then_some(()).ok_or_else(|| ENDED_AT_ONCE.into())
}

fn check_live_view_ended(
    world: &mut LinkWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    require_scenario_client(world, captures)?;
    let watched = world.trust.watched_run.clone();
    let watched = watched.ok_or("no client was linked")?;
    require_name(&captured(captures, 1)?, &watched.runner_name)?;
    let fleet = world.fleet()?;
    wait_for(OUTAGE_LIMIT, "the live view to end", || {
        Ok((!sees_live_view(fleet, &watched)).then_some(()))
    })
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
        pattern: "the app server stays out of reach for longer than a minute",
        handler: lose_app_server,
    },
    StepDefinition {
        pattern: "{string} no longer sees the live view of {string}",
        handler: check_live_view_ended,
    },
];
