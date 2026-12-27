use orchestration_core::device::RunnerLink;
use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;

use crate::checked_link_steps::connect_paired;
use crate::link_endpoints::{collect_frames, open_new_point};
use crate::link_world::{ConnectionOutcome, LinkWorld};
use crate::runners_steps::captured;

const SHARED_NETWORK: &str = "shared";

pub fn require_name(named: &str, expected: &str) -> Result<(), String> {
    if named != expected {
        return Err(format!("{named} is not {expected} of this scenario"));
    }
    Ok(())
}

fn place_client(
    world: &mut LinkWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let client_name = captured(captures, 0)?;
    world.client_name = Some(client_name.clone());
    world.place(client_name, captured(captures, 1)?);
    Ok(())
}

pub fn place_runner(
    world: &mut LinkWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let runner_name = captured(captures, 0)?;
    world.runner_name = Some(runner_name.clone());
    world.place(runner_name, captured(captures, 1)?);
    Ok(())
}

fn place_on_shared_network(
    world: &mut LinkWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let client_name = captured(captures, 0)?;
    let runner_name = captured(captures, 1)?;
    world.client_name = Some(client_name.clone());
    world.runner_name = Some(runner_name.clone());
    world.place(client_name, SHARED_NETWORK.to_owned());
    world.place(runner_name, SHARED_NETWORK.to_owned());
    Ok(())
}

fn connect_on_shared_network(
    world: &mut LinkWorld,
    dialer_name: &str,
) -> Result<ConnectionOutcome, String> {
    let runtime = world.runtime_handle()?;
    let dialer = open_new_point(&runtime)?;
    let answerer = open_new_point(&runtime)?;
    answerer.know_devices(vec![dialer.address()]);

    let answerer_address = answerer.address();
    let resources = &mut world.resources;
    resources.received_frames = Some(collect_frames(&runtime, answerer));
    runtime.block_on(resources.dial(dialer_name, dialer, &answerer_address))
}

fn connect_to_known_address(
    world: &mut LinkWorld,
    dialer_name: &str,
    answerer_name: &str,
) -> Result<ConnectionOutcome, String> {
    let answerer_address = world.known_address(answerer_name)?;
    let runtime = world.runtime_handle()?;
    let dialer = world.link_point(dialer_name)?;
    let connected = runtime.block_on(dialer.call_device(&answerer_address));
    match connected {
        Ok(link) => Ok(ConnectionOutcome::Linked(link.sender.link_kind())),
        Err(refusal) => Ok(ConnectionOutcome::Refused(refusal.to_string())),
    }
}

fn connect_machines(
    world: &mut LinkWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let dialer_name = captured(captures, 0)?;
    let answerer_name = captured(captures, 1)?;
    let is_address_known =
        world.resources.known_addresses.contains_key(&answerer_name);
    let is_answerer_paired =
        world.resources.paired.contains_key(&answerer_name);
    let outcome = if is_answerer_paired {
        connect_paired(world, &dialer_name, &answerer_name)?
    } else if is_address_known {
        connect_to_known_address(world, &dialer_name, &answerer_name)?
    } else if world.share_network(&dialer_name, &answerer_name) {
        connect_on_shared_network(world, &dialer_name)?
    } else {
        return Err(format!("no way links {dialer_name} to {answerer_name}"));
    };
    world.outcome = Some(outcome);
    Ok(())
}

fn check_direct(
    world: &mut LinkWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    match &world.outcome {
        Some(ConnectionOutcome::Linked(
            RunnerLink::Direct | RunnerLink::LocalNetwork,
        )) => Ok(()),
        outcome => Err(format!("the connection ended as {outcome:?}")),
    }
}

fn check_refused(
    world: &mut LinkWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    match &world.outcome {
        Some(ConnectionOutcome::Refused(_reason)) => Ok(()),
        outcome => Err(format!("the connection ended as {outcome:?}")),
    }
}

pub const LINK_STEPS: &[StepDefinition<LinkWorld>] = &[
    StepDefinition {
        pattern: "the client {string} is on the network {string}",
        handler: place_client,
    },
    StepDefinition {
        pattern: "the runner {string} is on the network {string}",
        handler: place_runner,
    },
    StepDefinition {
        pattern: "the client {string} and the runner {string} share a network",
        handler: place_on_shared_network,
    },
    StepDefinition {
        pattern: "{string} connects to {string}",
        handler: connect_machines,
    },
    StepDefinition {
        pattern: "the connection is direct",
        handler: check_direct,
    },
    StepDefinition {
        pattern: "the connection is refused",
        handler: check_refused,
    },
];
