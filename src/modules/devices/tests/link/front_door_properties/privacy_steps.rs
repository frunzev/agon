use std::iter;

use agon_modules::devices::EndpointSecret;
use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;

use crate::link::any_secret::any_secret;
use crate::link::front_door_properties::link_world::LinkWorld;
use crate::link::front_door_properties::meeting_steps::{
    name_pair, place_listener,
};
use crate::link::front_door_properties::shared_address::share_address;
use crate::link::front_door_properties::silent_crowd::is_heard_in_crowd;
use crate::link::front_door_properties::stranger_call::is_stranger_answered;
use crate::link::front_door_properties::town::{TOWN_PROTOCOL, build_runtime};
use crate::link::machine_scenarios::{describe, draw};

fn share_own_address(
    world: &mut LinkWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let [caller_secret, owner_secret] =
        [draw(any_secret())?, draw(any_secret())?];
    let sharing = share_address(&caller_secret, &owner_secret);
    let shared = build_runtime().map_err(describe)?.block_on(sharing);
    world.shared_address = Some(shared.map_err(describe)?);
    Ok(())
}

fn check_only_own_places(
    world: &mut LinkWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let shared = world.shared_address.as_ref();
    let shared = shared.ok_or("no address was shared")?;
    let place_count = shared.places.len();
    if place_count == 0 || shared.own_place_count != place_count {
        return Err(format!("the address is {shared:?}"));
    }
    Ok(())
}

fn send_as_a_stranger(
    world: &mut LinkWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let secrets = [draw(any_secret())?, draw(any_secret())?];
    let calling = is_stranger_answered(&secrets, &captures.texts[1]);
    let is_answered = build_runtime().map_err(describe)?.block_on(calling);
    world.is_stranger_answered = Some(is_answered.map_err(describe)?);
    Ok(())
}

fn check_no_answer(
    world: &mut LinkWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    match world.is_stranger_answered {
        Some(false) => Ok(()),
        Some(true) => Err(format!("{} got an answer", captures.texts[0])),
        None => Err("no stranger called".to_owned()),
    }
}

fn gather_silent_callers(
    world: &mut LinkWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let caller_count = captures.numbers[0].try_into().map_err(describe)?;
    world.silent_secrets = iter::repeat_with(|| draw(any_secret()))
        .take(caller_count)
        .collect::<Result<Vec<EndpointSecret>, String>>()?;
    Ok(())
}

fn connect(
    world: &mut LinkWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    if world.silent_secrets.is_empty() {
        return world.meet();
    }
    let secrets = [draw(any_secret())?, draw(any_secret())?];
    let calling = is_heard_in_crowd(&secrets, &world.silent_secrets);
    let is_heard = build_runtime().map_err(describe)?.block_on(calling);
    world.is_heard_in_crowd = Some(is_heard.map_err(describe)?);
    Ok(())
}

fn check_linked(
    world: &mut LinkWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    match world.is_heard_in_crowd {
        Some(true) => Ok(()),
        Some(false) => Err("the silent callers kept it waiting".to_owned()),
        None => world.require_linked().map(|_link_kind| ()),
    }
}

fn read_link(world: &LinkWorld) -> Result<Vec<u8>, String> {
    world.require_linked()?;
    let road = &world.meeting()?.road;
    if road.outward.is_empty() || road.homeward.is_empty() {
        return Err("the listener recorded nothing".to_owned());
    }
    Ok([road.outward.as_slice(), road.homeward.as_slice()].concat())
}

pub fn require_absent(recorded: &[u8], secret: &[u8]) -> Result<(), String> {
    let mut parts = recorded.windows(secret.len());
    if parts.any(|part| part == secret) {
        return Err(format!("the listener found {secret:02x?}"));
    }
    Ok(())
}

fn check_encrypted(
    world: &mut LinkWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let recorded = read_link(world)?;
    for word in &world.plan.words {
        require_absent(&recorded, word.as_bytes())?;
    }
    Ok(())
}

fn check_no_key_shown(
    world: &mut LinkWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let recorded = read_link(world)?;
    for address in &world.meeting()?.addresses {
        require_absent(&recorded, &address.endpoint_public_key)?;
        require_absent(&recorded, &address.door_public_key)?;
    }
    Ok(())
}

fn check_no_app_name_shown(
    world: &mut LinkWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    require_absent(&read_link(world)?, TOWN_PROTOCOL)
}

pub const PRIVACY_STEPS: &[StepDefinition<LinkWorld>] = &[
    StepDefinition {
        pattern: "{string} connects to {string}",
        handler: connect,
    },
    StepDefinition {
        pattern: "{string} and {string} are linked",
        handler: check_linked,
    },
    StepDefinition {
        pattern: "{string} shares its address",
        handler: share_own_address,
    },
    StepDefinition {
        pattern: "every place in the address belongs to {string}",
        handler: check_only_own_places,
    },
    StepDefinition {
        pattern: "the runner {string} waits for its machines",
        handler: place_listener,
    },
    StepDefinition {
        pattern: "the machine {string} sends {string} to the address of \
                  {string}",
        handler: send_as_a_stranger,
    },
    StepDefinition {
        pattern: "{string} gets no answer",
        handler: check_no_answer,
    },
    StepDefinition {
        pattern: "{int} callers reached {string} and then went silent",
        handler: gather_silent_callers,
    },
    StepDefinition {
        pattern: "a listener records the link of {string} and {string}",
        handler: name_pair,
    },
    StepDefinition {
        pattern: "the link is encrypted",
        handler: check_encrypted,
    },
    StepDefinition {
        pattern: "the listener finds neither machine's key in the link",
        handler: check_no_key_shown,
    },
    StepDefinition {
        pattern: "the listener does not find the app's name in the link",
        handler: check_no_app_name_shown,
    },
];
