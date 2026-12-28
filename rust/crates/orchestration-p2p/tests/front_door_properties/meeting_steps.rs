use orchestration_core::device::RunnerLink;
use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;

use crate::link_world::{LinkWorld, WORD_PATTERN};
use crate::machine_scenarios::draw;
use crate::mortal_binder::DEAD_AT_ONCE;
use crate::street::Way;

pub fn name_pair(
    world: &mut LinkWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let [caller, listener] = captures.texts.as_slice() else {
        return Err("a pair has two names".to_owned());
    };
    world.name_two(caller, listener);
    Ok(())
}

fn share_a_network(
    world: &mut LinkWorld,
    captures: &StepCaptures,
    table: &DataTable,
) -> Result<(), String> {
    world.are_neighbours = true;
    name_pair(world, captures, table)
}

fn place_caller(
    world: &mut LinkWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let first_name = captures.texts.first();
    world.name_caller(first_name.ok_or("the client has no name")?);
    Ok(())
}

pub fn place_listener(
    world: &mut LinkWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let first_name = captures.texts.first();
    world.name_listener(first_name.ok_or("the runner has no name")?);
    Ok(())
}

fn add_outside_address(
    world: &mut LinkWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    if world.is_caller(&captures.texts[0])? {
        return Err("only the runner has an outside address".to_owned());
    }
    let networks = &mut world.plan.caller_surroundings.networks;
    networks.retain(|network| network.own_ip.is_ipv4());
    Ok(())
}

fn block_the_way(
    world: &mut LinkWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    if world.roles.is_empty() {
        return Err("there are no two machines yet".to_owned());
    }
    world.plan.way = Way::Blocked;
    Ok(())
}

fn lose_connection_asleep(
    world: &mut LinkWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    if !world.is_caller(&captures.texts[0])? {
        return Err("only the app of the client slept".to_owned());
    }
    world.plan.caller_fates = vec![DEAD_AT_ONCE];
    Ok(())
}

fn move_once(
    world: &mut LinkWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    world.plan.words = vec![draw(WORD_PATTERN)?, draw(WORD_PATTERN)?];
    Ok(())
}

fn say_from_a_new_network(
    world: &mut LinkWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    if !world.is_caller(&captures.texts[0])? {
        return Err("only the client moves".to_owned());
    }
    world.plan.words.push(captures.texts[1].clone());
    Ok(())
}

fn check_both_heard(
    world: &mut LinkWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    world.meet()?;
    let heard_words = &world.meeting()?.heard_words;
    if heard_words != &captures.texts[1..] {
        return Err(format!("only {heard_words:?} was heard"));
    }
    Ok(())
}

fn check_direct(
    world: &mut LinkWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    match world.require_linked()? {
        RunnerLink::LocalNetwork | RunnerLink::Direct => Ok(()),
        RunnerLink::Unreachable => Err("the link is closed".to_owned()),
    }
}

fn check_not_linked(
    world: &mut LinkWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    match world.meeting()?.link_kind {
        None => Ok(()),
        Some(link_kind) => Err(format!("they are linked: {link_kind:?}")),
    }
}

fn check_only_shared_network_used(
    world: &mut LinkWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let link_kind = world.require_linked()?;
    if link_kind != RunnerLink::LocalNetwork {
        return Err(format!("the link is {link_kind:?}"));
    }
    if world.meeting()?.is_outside_place_called {
        return Err("the outside address was called".to_owned());
    }
    Ok(())
}

fn check_nobody_else_called(
    world: &mut LinkWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let meeting = world.meeting()?;
    if meeting.road.outward.is_empty() {
        return Err("the machine did not even try".to_owned());
    }
    if meeting.is_another_computer_called {
        return Err("another computer was called".to_owned());
    }
    Ok(())
}

pub const MEETING_STEPS: &[StepDefinition<LinkWorld>] = &[
    StepDefinition {
        pattern: "the client {string} and the runner {string} share a network",
        handler: share_a_network,
    },
    StepDefinition {
        pattern: "the client {string} and the runner {string} are paired",
        handler: name_pair,
    },
    StepDefinition {
        pattern: "the client {string} is on the network {string}",
        handler: place_caller,
    },
    StepDefinition {
        pattern: "the runner {string} is on the network {string}",
        handler: place_listener,
    },
    StepDefinition {
        pattern: "{string} also has an address outside that network",
        handler: add_outside_address,
    },
    StepDefinition {
        pattern: "a direct link between them is blocked",
        handler: block_the_way,
    },
    StepDefinition {
        pattern: "the system took the connection of {string} while its app \
                  slept",
        handler: lose_connection_asleep,
    },
    StepDefinition {
        pattern: "{string} moved from the network {string} to the network \
                  {string}",
        handler: move_once,
    },
    StepDefinition {
        pattern: "{string} sends {string} from the network {string}",
        handler: say_from_a_new_network,
    },
    StepDefinition {
        pattern: "{string} received {string} and {string}",
        handler: check_both_heard,
    },
    StepDefinition {
        pattern: "the connection is direct",
        handler: check_direct,
    },
    StepDefinition {
        pattern: "the user entered no new code",
        handler: check_direct,
    },
    StepDefinition {
        pattern: "the connection fails",
        handler: check_not_linked,
    },
    StepDefinition {
        pattern: "{string} uses only the address on the shared network",
        handler: check_only_shared_network_used,
    },
    StepDefinition {
        pattern: "{string} sent nothing to any other computer",
        handler: check_nobody_else_called,
    },
];
