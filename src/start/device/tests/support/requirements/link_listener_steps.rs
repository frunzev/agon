use agon_modules::devices::PeerAddress;
use agon_modules::tasks::{ClientMessage, decode_link_message};
use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;
use tokio::time::timeout;

use crate::support::error_description::describe;
use crate::support::requirements::fleet_text::contains_text;
use crate::support::requirements::link_endpoints::{
    LINK_LIMIT, carry_text, collect_frames, find_loopback_place,
    open_new_point, send_text,
};
use crate::support::requirements::link_hop::LinkHop;
use crate::support::requirements::link_steps::require_name;
use crate::support::requirements::link_world::LinkWorld;
use crate::support::requirements::runners_steps::captured;

pub fn link_through_hop(world: &mut LinkWorld) -> Result<(), String> {
    let (client_name, _runner_name) = world.linked_pair()?;
    let runtime = world.runtime_handle()?;
    let client = open_new_point(&runtime)?;
    let runner = open_new_point(&runtime)?;
    runner.know_devices(vec![client.address()]);

    let runner_address = runner.address();
    let runner_place = find_loopback_place(&runner_address)?;
    let hop = runtime.block_on(LinkHop::open(runner_place))?;
    let address_through_hop = PeerAddress {
        direct_addresses: vec![hop.address],
        ..runner_address
    };
    let resources = &mut world.resources;
    resources.received_frames = Some(collect_frames(&runtime, runner));
    resources.hop = Some(hop);
    runtime.block_on(resources.dial(
        &client_name,
        client,
        &address_through_hop,
    ))?;
    Ok(())
}

fn record_link(
    world: &mut LinkWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    link_through_hop(world)
}

fn send_chat_message(
    world: &mut LinkWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let (client_name, runner_name) = world.linked_pair()?;
    require_name(&captured(captures, 0)?, &client_name)?;
    let text = captured(captures, 1)?;
    require_name(&captured(captures, 2)?, &runner_name)?;
    let runtime = world.runtime_handle()?;
    let resources = &mut world.resources;
    let link = resources.link.as_mut().ok_or("nothing is linked")?;
    let frames = resources.received_frames.as_mut().ok_or("no receiver")?;
    runtime.block_on(async {
        send_text(link, &text).await?;
        let receiving = timeout(LINK_LIMIT, frames.recv()).await;
        let frame = receiving.map_err(describe)?.ok_or("the link closed")?;
        let message: ClientMessage =
            decode_link_message(&frame).map_err(describe)?;
        if message != carry_text(&text) {
            return Err(format!("{runner_name} received {message:?}"));
        }
        Ok(())
    })
}

fn check_listener_saw_no_plain_text(
    world: &mut LinkWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let text = captured(captures, 0)?;
    let hop = world.resources.hop.as_ref().ok_or("nobody listens")?;
    let carried_bytes = hop.carried_bytes();
    if carried_bytes.is_empty() {
        return Err("the listener recorded nothing".to_owned());
    }
    if contains_text(&carried_bytes, &text) {
        return Err(format!("the listener saw {text} in readable form"));
    }
    Ok(())
}

pub const LISTENER_STEPS: &[StepDefinition<LinkWorld>] = &[
    StepDefinition {
        pattern: "a listener on the network records their link",
        handler: record_link,
    },
    StepDefinition {
        pattern: "{string} sends the chat message {string} to {string}",
        handler: send_chat_message,
    },
    StepDefinition {
        pattern: "the listener never sees {string} in readable form",
        handler: check_listener_saw_no_plain_text,
    },
];
