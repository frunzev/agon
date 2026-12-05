use std::sync::Arc;

use orchestration_core::device::RunnerLink;
use orchestration_p2p::peer_address::add_same_machine_addresses;
use orchestration_p2p::peer_configuration::RelayChoice;
use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;

use crate::checked_link_steps::connect_paired;
use crate::link_endpoints::{
    bind_peer_endpoint, collect_frames, connect_within_limit,
    draw_endpoint_secret,
};
use crate::link_relay_steps::connect_through_relay;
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

fn place_runner(
    world: &mut LinkWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let runner_name = captured(captures, 0)?;
    world.runner_name = Some(runner_name.clone());
    world.place(runner_name, captured(captures, 1)?);
    Ok(())
}

fn block_direct_link(
    world: &mut LinkWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    world.linked_pair()?;
    world.is_direct_link_blocked = true;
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
    let resources = &mut world.resources;
    runtime.block_on(async {
        let dialer_secret = draw_endpoint_secret()?;
        let answerer_secret = draw_endpoint_secret()?;
        let dialer =
            bind_peer_endpoint(dialer_secret, RelayChoice::Disabled).await?;
        let answerer =
            bind_peer_endpoint(answerer_secret, RelayChoice::Disabled).await?;
        let answerer_address =
            add_same_machine_addresses(answerer.peer_address());
        let frames = collect_frames(Arc::new(answerer));
        resources.received_frames = Some(frames);
        let connected = connect_within_limit(&dialer, &answerer_address).await;
        resources.endpoints.insert(dialer_name.to_owned(), dialer);
        let link = connected?;
        let link_kind = link.sender.link_kind();
        resources.link = Some(link);
        Ok(ConnectionOutcome::Linked(link_kind))
    })
}

fn connect_to_known_address(
    world: &mut LinkWorld,
    dialer_name: &str,
    answerer_name: &str,
) -> Result<ConnectionOutcome, String> {
    let answerer_address = world.known_address(answerer_name)?;
    let runtime = world.runtime_handle()?;
    let dialer = world.endpoint(dialer_name)?;
    let connected =
        runtime.block_on(connect_within_limit(dialer, &answerer_address));
    match connected {
        Ok(link) => Ok(ConnectionOutcome::Linked(link.sender.link_kind())),
        Err(refusal) => Ok(ConnectionOutcome::Refused(refusal)),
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
    } else if world.is_direct_link_blocked {
        connect_through_relay(world, &dialer_name)?
    } else if world.share_network(&dialer_name, &answerer_name) {
        connect_on_shared_network(world, &dialer_name)?
    } else {
        return Err(format!("no way links {dialer_name} to {answerer_name}"));
    };
    world.outcome = Some(outcome);
    Ok(())
}

fn check_link_kind(
    world: &LinkWorld,
    expected_kind: RunnerLink,
) -> Result<(), String> {
    match &world.outcome {
        Some(ConnectionOutcome::Linked(kind)) if *kind == expected_kind => {
            Ok(())
        }
        outcome => Err(format!("the connection ended as {outcome:?}")),
    }
}

fn check_through_relay(
    world: &mut LinkWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    check_link_kind(world, RunnerLink::Relay)
}

fn check_direct(
    world: &mut LinkWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    check_link_kind(world, RunnerLink::Direct)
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
        pattern: "a direct link between them is blocked",
        handler: block_direct_link,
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
        pattern: "the connection goes through the relay",
        handler: check_through_relay,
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
