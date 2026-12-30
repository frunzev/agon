use agon_modules::devices::NetworkReach;
use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;

use crate::link::any_secret::any_secret;
use crate::link::front_door_properties::link_world::LinkWorld;
use crate::link::front_door_properties::relay_talks::talk_until_kept_home;
use crate::link::front_door_properties::town::build_runtime;
use crate::link::machine_scenarios::{describe, draw};

fn find_role(
    world: &LinkWorld,
    captures: &StepCaptures,
) -> Result<usize, String> {
    let is_caller = world.is_caller(&captures.texts[0])?;
    Ok(usize::from(!is_caller))
}

fn keep_home(
    world: &mut LinkWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let role = find_role(world, captures)?;
    world.plan.reaches[role] = NetworkReach::SameNetworkOnly;
    Ok(())
}

fn check_unknown_to_relay(
    world: &mut LinkWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let role = find_role(world, captures)?;
    let meeting = world.meeting()?;
    let relay_visits = meeting.relay_visits;
    if meeting.link_kind.is_none() && !relay_visits[1 - role] {
        return Err("the other machine did not even wait there".to_owned());
    }
    if relay_visits[role] {
        return Err(format!("{} went to the relay", captures.texts[0]));
    }
    Ok(())
}

fn turn_off_while_linked(
    world: &mut LinkWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    if world.is_caller(&captures.texts[0])? {
        return Err("only the runner turns it off".to_owned());
    }
    let secrets = [draw(any_secret())?, draw(any_secret())?];
    let runtime = build_runtime().map_err(describe)?;
    let told = runtime.block_on(talk_until_kept_home(secrets));
    world.words_told = Some(told.map_err(describe)?);
    Ok(())
}

pub const KEPT_HOME_STEPS: &[StepDefinition<LinkWorld>] = &[
    StepDefinition {
        pattern: "{string} does not connect across networks",
        handler: keep_home,
    },
    StepDefinition {
        pattern: "the relay never hears from {string}",
        handler: check_unknown_to_relay,
    },
    StepDefinition {
        pattern: "the user turns connecting across networks off on {string}",
        handler: turn_off_while_linked,
    },
];
