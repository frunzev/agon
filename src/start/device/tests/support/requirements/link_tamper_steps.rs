use std::thread;
use std::time::Duration;

use agon_modules::devices::{EndpointKeys, generate_peer_secret};
use agon_modules::tasks::{ClientMessage, decode_link_message};
use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;
use tokio::time::timeout;

use crate::support::error_description::describe;
use crate::support::requirements::link_endpoints::{
    LINK_LIMIT, open_new_point, send_text, spawn_link_watch,
};
use crate::support::requirements::link_listener_steps::link_through_hop;
use crate::support::requirements::link_steps::require_name;
use crate::support::requirements::link_world::LinkWorld;
use crate::support::requirements::runners_steps::captured;

const ATTACKER_NAME: &str = "attacker";
const ALTERED_MESSAGE_TEXT: &str = "merge the branch";
const QUIET_PERIOD: Duration = Duration::from_secs(3);

fn learn_runner_key(
    world: &mut LinkWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let client_name = captured(captures, 0)?;
    let runner_secret = generate_peer_secret().map_err(describe)?;
    let runner_keys = EndpointKeys::from_secret(&runner_secret);
    world.known_keys.insert(captured(captures, 1)?, runner_keys);

    let runtime = world.runtime_handle()?;
    let client = open_new_point(&runtime)?;
    world.client_name = Some(client_name.clone());
    world.resources.link_points.insert(client_name, client);
    Ok(())
}

fn answer_as_attacker(
    world: &mut LinkWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let runner_name = captured(captures, 0)?;
    let client_name = world.client_name.clone().ok_or("no client")?;
    let client_address = world.link_point(&client_name)?.address();
    let runtime = world.runtime_handle()?;
    let attacker = open_new_point(&runtime)?;
    attacker.know_devices(vec![client_address]);

    let runner_keys = world.known_keys.get(&runner_name);
    let runner_keys = runner_keys
        .ok_or_else(|| format!("nobody knows the key of {runner_name}"))?;
    let attacker_places = attacker.address().direct_addresses;
    let posing_address = runner_keys.address_at(attacker_places);
    let attacker_watch = spawn_link_watch(&runtime, attacker, LINK_LIMIT);
    let resources = &mut world.resources;
    resources.attacker_watch = Some(attacker_watch);
    resources
        .known_addresses
        .insert(runner_name, posing_address);
    Ok(())
}

fn check_nothing_sent_to_attacker(
    world: &mut LinkWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    world.link_point(&captured(captures, 0)?)?;
    thread::sleep(QUIET_PERIOD);
    let runtime = world.runtime_handle()?;
    let watch = world.resources.attacker_watch.take();
    let watch = watch.ok_or_else(|| format!("no {ATTACKER_NAME} listens"))?;
    if !watch.is_finished() {
        watch.abort();
        return Ok(());
    }
    let has_linked = runtime.block_on(watch).unwrap_or_default();
    if has_linked {
        return Err(format!("the {ATTACKER_NAME} received a link"));
    }
    Ok(())
}

fn link_pair(
    world: &mut LinkWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    world.client_name = Some(captured(captures, 0)?);
    world.runner_name = Some(captured(captures, 1)?);
    link_through_hop(world)
}

fn alter_message_on_the_way(
    world: &mut LinkWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let (client_name, _runner_name) = world.linked_pair()?;
    require_name(&captured(captures, 0)?, &client_name)?;
    let runtime = world.runtime_handle()?;
    let resources = &mut world.resources;
    let hop = resources.hop.as_ref().ok_or("the link has no hop")?;
    hop.start_altering();
    let link = resources.link.as_mut().ok_or("nothing is linked")?;
    runtime.block_on(send_text(link, ALTERED_MESSAGE_TEXT))
}

fn check_message_rejected(
    world: &mut LinkWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let (_client_name, runner_name) = world.linked_pair()?;
    require_name(&captured(captures, 0)?, &runner_name)?;
    let runtime = world.runtime_handle()?;
    let resources = &mut world.resources;
    let frames = resources.received_frames.as_mut().ok_or("no receiver")?;
    let receiving =
        runtime.block_on(async { timeout(QUIET_PERIOD, frames.recv()).await });
    if let Ok(Some(frame)) = receiving {
        let message = decode_link_message::<ClientMessage>(&frame);
        return Err(format!("the runner accepted {message:?}"));
    }
    let hop = resources.hop.as_ref().ok_or("the link has no hop")?;
    if hop.count_altered_datagrams() == 0 {
        return Err("nothing was altered on the way".to_owned());
    }
    Ok(())
}

pub const TAMPER_STEPS: &[StepDefinition<LinkWorld>] = &[
    StepDefinition {
        pattern: "the client {string} knows the key of the runner {string}",
        handler: learn_runner_key,
    },
    StepDefinition {
        pattern: "an attacker answers at the address of {string} with \
                  another key",
        handler: answer_as_attacker,
    },
    StepDefinition {
        pattern: "{string} sends nothing to the attacker",
        handler: check_nothing_sent_to_attacker,
    },
    StepDefinition {
        pattern: "the client {string} and the runner {string} are linked",
        handler: link_pair,
    },
    StepDefinition {
        pattern: "a message from {string} is altered on the way",
        handler: alter_message_on_the_way,
    },
    StepDefinition {
        pattern: "{string} rejects the message",
        handler: check_message_rejected,
    },
];
