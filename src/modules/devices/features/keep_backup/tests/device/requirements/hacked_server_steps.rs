use std::net::{Ipv4Addr, SocketAddr};
use std::sync::Arc;
use std::time::Duration;

use agon_modules::devices::{
    EndpointKeys, EndpointSecret, PeerDialer, ServerAddress, ServerClient,
    StoredState, sign_peer_address, sign_server_term,
};
use agon_shared::encryption::DeviceIdentity;
use chrono::Utc;
use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;
use tokio::runtime::Runtime;
use tokio::time::timeout;

use super::helper_device_steps::describe_helper;
use crate::support::error_description::describe;
use crate::support::link_points::open_point;
use crate::support::requirements::backups_world::BackupsWorld;
use crate::support::requirements::runners_steps::captured;
use crate::support::server_properties::fixtures::identity_from_seed;

const MADE_UP_SEED: u8 = 77;
const MADE_UP_SECRET: [u8; 32] = [77; 32];
const UNUSED_PORT: u16 = 9;
const LONGEST_REFUSAL: Duration = Duration::from_secs(10);

fn list_made_up_device(
    world: &mut BackupsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let made_up = identity_from_seed(MADE_UP_SEED);
    let name = captured(captures, 1)?;
    change_server_data(world, &captured(captures, 0)?, |state, own| {
        let template = state
            .devices
            .get(&own.device_id())
            .ok_or("the app server does not list its own device")?;
        let mut listed = describe_helper(&made_up, name, template);
        let place = SocketAddr::from((Ipv4Addr::LOCALHOST, UNUSED_PORT));
        let keys =
            EndpointKeys::from_secret(&EndpointSecret::new(MADE_UP_SECRET));
        let address = keys.address_at(vec![place]);
        listed.peer_address =
            Some(sign_peer_address(&made_up, &address, Utc::now()));
        state.devices.insert(listed.id.clone(), listed);
        Ok(())
    })?;
    for machine_name in world.machine_names() {
        if world.machine(&machine_name)?.holds_server_data() {
            world.wait_for_same_copy(&machine_name)?;
        }
    }
    Ok(())
}

fn claim_the_last_number(
    world: &mut BackupsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let machine_name = captured(captures, 0)?;
    let server_id = world
        .machine(&machine_name)?
        .read_server_identity()?
        .device_id();
    change_server_data(world, &machine_name, |state, own| {
        state.server_group.term =
            Some(sign_server_term(own, u64::MAX, server_id));
        Ok(())
    })
}

pub fn change_server_data(
    world: &mut BackupsWorld,
    machine_name: &str,
    change: impl FnOnce(&mut StoredState, &DeviceIdentity) -> Result<(), String>,
) -> Result<(), String> {
    let machine = world.machine_mut(machine_name)?;
    machine.stop();
    let mut state: StoredState =
        serde_json::from_value(machine.read_server_data()?)
            .map_err(describe)?;
    change(&mut state, &machine.read_identity()?)?;
    state.revision += 1;
    let changed = serde_json::to_value(state).map_err(describe)?;
    machine.write_server_data(&changed)?;
    machine.start_again()
}

fn check_gives_nothing(
    world: &mut BackupsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let serving = world.machine(&captured(captures, 0)?)?;
    let address = ServerAddress::parse(&serving.read_hosted_address()?)
        .map_err(describe)?;
    let asked = Runtime::new()
        .map_err(describe)?
        .block_on(ask_as_made_up_device(&address))?;
    if asked {
        return Err(format!("{} got an answer", captured(captures, 1)?));
    }
    Ok(())
}

async fn ask_as_made_up_device(
    address: &ServerAddress,
) -> Result<bool, String> {
    let secret = EndpointSecret::new(MADE_UP_SECRET);
    let point = Arc::new(open_point(&secret).map_err(describe)?);
    let dialer = Arc::new(PeerDialer::default());
    dialer.call_from(&point);
    let server = ServerClient::connect(address, &dialer).map_err(describe)?;
    let made_up = Arc::new(identity_from_seed(MADE_UP_SEED));
    let asking = async {
        server
            .signed(&made_up)
            .list_unproven_devices()
            .await
            .is_ok()
    };
    let is_answered = timeout(LONGEST_REFUSAL, asking).await.unwrap_or(false);
    point.close().await;
    Ok(is_answered)
}

pub const HACKED_SERVER_STEPS: &[StepDefinition<BackupsWorld>] = &[
    StepDefinition {
        pattern: "{string} lists {string} although no device let it in",
        handler: list_made_up_device,
    },
    StepDefinition {
        pattern: "{string} claims the last possible number as the app server",
        handler: claim_the_last_number,
    },
    StepDefinition {
        pattern: "the app server on {string} gives {string} nothing",
        handler: check_gives_nothing,
    },
];
