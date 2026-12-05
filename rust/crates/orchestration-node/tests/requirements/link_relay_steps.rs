use std::sync::Arc;

use orchestration_node::live_link_messages::{
    ClientMessage, decode_link_message,
};
use orchestration_p2p::peer_configuration::RelayChoice;
use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;
use tokio::time::timeout;

use crate::fleet_text::{contains_text, describe};
use crate::link_endpoints::{
    LINK_LIMIT, accept_raw_connection, address_at, bind_peer_endpoint,
    bind_relay_only_endpoint, collect_frames, connect_within_limit,
    draw_endpoint_secret, find_loopback_address, send_chat,
};
use crate::link_hop::LinkHop;
use crate::link_steps::require_name;
use crate::link_world::{ConnectionOutcome, LinkWorld};
use crate::runners_steps::captured;

pub fn connect_through_relay(
    world: &mut LinkWorld,
    dialer_name: &str,
) -> Result<ConnectionOutcome, String> {
    let runtime = world.runtime_handle()?;
    let resources = &mut world.resources;
    runtime.block_on(async {
        let answerer_secret = draw_endpoint_secret()?;
        let (answerer, answerer_address) =
            bind_relay_only_endpoint(&answerer_secret).await?;
        let acceptance = tokio::spawn(accept_raw_connection(answerer));
        resources.raw_acceptance = Some(acceptance);
        let dialer_secret = draw_endpoint_secret()?;
        let dialer =
            bind_peer_endpoint(dialer_secret, RelayChoice::Default).await?;
        let connected = connect_within_limit(&dialer, &answerer_address).await;
        resources.endpoints.insert(dialer_name.to_owned(), dialer);
        let link = connected?;
        let link_kind = link.sender.link_kind();
        resources.link = Some(link);
        Ok(ConnectionOutcome::Linked(link_kind))
    })
}

pub fn link_through_hop(world: &mut LinkWorld) -> Result<(), String> {
    let (client_name, _runner_name) = world.linked_pair()?;
    let runtime = world.runtime_handle()?;
    let resources = &mut world.resources;
    runtime.block_on(async {
        let client_secret = draw_endpoint_secret()?;
        let runner_secret = draw_endpoint_secret()?;
        let client =
            bind_peer_endpoint(client_secret, RelayChoice::Disabled).await?;
        let runner =
            bind_peer_endpoint(runner_secret, RelayChoice::Disabled).await?;
        let runner_key = runner.peer_address().endpoint_public_key;
        let hop = LinkHop::open(find_loopback_address(&runner)?).await?;
        let address_through_hop = address_at(runner_key, hop.address);
        let frames = collect_frames(Arc::new(runner));
        resources.received_frames = Some(frames);
        resources.hop = Some(hop);
        let connected =
            connect_within_limit(&client, &address_through_hop).await;
        resources.endpoints.insert(client_name, client);
        resources.link = Some(connected?);
        Ok(())
    })
}

fn route_link_through_relay(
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
        send_chat(link, &text).await?;
        let receiving = timeout(LINK_LIMIT, frames.recv()).await;
        let frame = receiving.map_err(describe)?.ok_or("the link closed")?;
        let message: ClientMessage =
            decode_link_message(&frame).map_err(describe)?;
        let sent = ClientMessage::Chat { text: text.clone() };
        if message != sent {
            return Err(format!("{runner_name} received {message:?}"));
        }
        Ok(())
    })
}

fn check_relay_saw_no_plain_text(
    world: &mut LinkWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let text = captured(captures, 0)?;
    let hop = world.resources.hop.as_ref().ok_or("no relay carries it")?;
    let carried_bytes = hop.carried_bytes();
    if carried_bytes.is_empty() {
        return Err("the relay carried nothing".to_owned());
    }
    if contains_text(&carried_bytes, &text) {
        return Err(format!("the relay received {text} in readable form"));
    }
    Ok(())
}

pub const RELAY_STEPS: &[StepDefinition<LinkWorld>] = &[
    StepDefinition {
        pattern: "their link goes through the relay",
        handler: route_link_through_relay,
    },
    StepDefinition {
        pattern: "{string} sends the chat message {string} to {string}",
        handler: send_chat_message,
    },
    StepDefinition {
        pattern: "the relay never receives {string} in readable form",
        handler: check_relay_saw_no_plain_text,
    },
];
