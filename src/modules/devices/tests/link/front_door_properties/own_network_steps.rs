use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;

use crate::link::front_door_properties::link_world::LinkWorld;
use crate::link::front_door_properties::linked_pair::on_another_network;
use crate::link::own_machine::inside_own_machine;

fn call_every_network(
    world: &mut LinkWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    if !world.is_caller(&captures.texts[0])? {
        return Err("only the client calls".to_owned());
    }
    world.plan.caller_surroundings = inside_own_machine();
    world.plan.listener_surroundings = on_another_network();
    Ok(())
}

fn check_nothing_sent_straight(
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

pub const OWN_NETWORK_STEPS: &[StepDefinition<LinkWorld>] = &[
    StepDefinition {
        pattern: "a changed app on {string} writes to every network",
        handler: call_every_network,
    },
    StepDefinition {
        pattern: "{string} sent nothing straight to the network {string}",
        handler: check_nothing_sent_straight,
    },
];
