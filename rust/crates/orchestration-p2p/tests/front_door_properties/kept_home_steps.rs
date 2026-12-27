use orchestration_p2p::endpoint_secret::EndpointSecret;
use orchestration_p2p::peer_error::PeerError;
use orchestration_p2p::surroundings::NetworkReach;
use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;

use crate::any_secret::any_secret;
use crate::distant_pair::{
    link_from_elsewhere, on_another_network, start_talking, tell_both_ways,
};
use crate::link_world::LinkWorld;
use crate::machine_scenarios::{describe, draw};
use crate::meeting_steps::name_pair;
use crate::own_machine::OWN_IP;
use crate::street::Way;
use crate::town::build_runtime;

fn keep_home(
    world: &mut LinkWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let is_caller = world.is_caller(&captures.texts[0])?;
    let surroundings = if is_caller {
        &mut world.plan.caller_surroundings
    } else {
        &mut world.plan.listener_surroundings
    };
    if world.are_neighbours {
        surroundings.reach = NetworkReach::SameNetworkOnly;
    } else {
        *surroundings = on_another_network(NetworkReach::SameNetworkOnly);
        world.plan.way = Way::Forbidden;
    }
    Ok(())
}

fn check_nothing_left_the_network(
    world: &mut LinkWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let is_caller = world.is_caller(&captures.texts[0])?;
    let meeting = world.meeting()?;
    let [road, road_back] = [&meeting.road, &meeting.road_back];
    let (own_letters, other_letters) = if is_caller {
        ([&road.outward, &road_back.homeward], &road_back.outward)
    } else {
        ([&road.homeward, &road_back.outward], &road.outward)
    };
    if other_letters.is_empty() {
        return Err("the other machine did not even call".to_owned());
    }
    if own_letters.iter().any(|letters| !letters.is_empty()) {
        return Err(format!("{} sent something out", captures.texts[0]));
    }
    Ok(())
}

async fn talk_before_and_after(
    secrets: [EndpointSecret; 2],
) -> Result<[[bool; 2]; 2], PeerError> {
    let [caller_secret, home_secret] = secrets;
    let linked =
        link_from_elsewhere(&caller_secret, &home_secret, OWN_IP).await?;
    let mut talk = start_talking(&linked.link, &linked.guest).await?;
    let before = tell_both_ways(&mut talk).await;
    let front_door = &linked.home.front_door;
    front_door.set_reach(NetworkReach::SameNetworkOnly);
    let after = tell_both_ways(&mut talk).await;
    Ok([before, after])
}

fn turn_off_while_linked(
    world: &mut LinkWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let secrets = [draw(any_secret())?, draw(any_secret())?];
    let runtime = build_runtime().map_err(describe)?;
    let told = runtime.block_on(talk_before_and_after(secrets));
    world.words_told = Some(told.map_err(describe)?);
    Ok(())
}

fn check_nothing_passes(
    world: &mut LinkWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    match world.words_told {
        Some([[true, true], [false, false]]) => Ok(()),
        told => Err(format!("before and after were told {told:?}")),
    }
}

pub const KEPT_HOME_STEPS: &[StepDefinition<LinkWorld>] = &[
    StepDefinition {
        pattern: "{string} does not connect across networks",
        handler: keep_home,
    },
    StepDefinition {
        pattern: "{string} sent nothing outside the network {string}",
        handler: check_nothing_left_the_network,
    },
    StepDefinition {
        pattern: "{string} and {string} are linked across two networks",
        handler: name_pair,
    },
    StepDefinition {
        pattern: "the user turns connecting across networks off on {string}",
        handler: turn_off_while_linked,
    },
    StepDefinition {
        pattern: "nothing more passes between {string} and {string}",
        handler: check_nothing_passes,
    },
];
