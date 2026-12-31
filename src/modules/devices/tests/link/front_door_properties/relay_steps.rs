use agon_modules::devices::RunnerLink;
use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;
use proptest::prelude::any;

use crate::link::any_secret::any_secret;
use crate::link::front_door_properties::broken_calls::{
    LONGEST_REFUSAL, any_broken_calls,
};
use crate::link::front_door_properties::false_courier::Trick;
use crate::link::front_door_properties::link_world::LinkWorld;
use crate::link::front_door_properties::meeting_steps::name_pair;
use crate::link::front_door_properties::privacy_steps::require_absent;
use crate::link::front_door_properties::relay_talks::{
    is_answered_through_relay, send_broken_calls, talk_until_revoked,
    talk_while_moving,
};
use crate::link::front_door_properties::town::build_runtime;
use crate::link::machine_scenarios::{describe, draw};

const EVERY_BIT: u8 = u8::MAX;

fn move_away_while_linked(
    world: &mut LinkWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    if world.is_caller(&captures.texts[0])? {
        return Err("only the runner moves".to_owned());
    }
    let secrets = [draw(any_secret())?, draw(any_secret())?];
    let runtime = build_runtime().map_err(describe)?;
    let talked = runtime.block_on(talk_while_moving(secrets));
    let (words_told, link_kind) = talked.map_err(describe)?;
    world.words_told = Some(words_told);
    world.moved_link_kind = Some(link_kind);
    Ok(())
}

fn revoke_while_linked(
    world: &mut LinkWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    if !world.is_caller(&captures.texts[0])? {
        return Err("only the client is revoked".to_owned());
    }
    let secrets = [draw(any_secret())?, draw(any_secret())?];
    let runtime = build_runtime().map_err(describe)?;
    let told = runtime.block_on(talk_until_revoked(secrets));
    world.words_told = Some(told.map_err(describe)?);
    Ok(())
}

fn call_through_relay(
    world: &mut LinkWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let secrets = [
        draw(any_secret())?,
        draw(any_secret())?,
        draw(any_secret())?,
    ];
    let runtime = build_runtime().map_err(describe)?;
    let is_answered = runtime.block_on(is_answered_through_relay(secrets));
    world.is_stranger_answered = Some(is_answered.map_err(describe)?);
    Ok(())
}

fn send_broken_calls_through_relay(
    world: &mut LinkWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let secrets = [
        draw(any_secret())?,
        draw(any_secret())?,
        draw(any_secret())?,
    ];
    let calls = draw(any_broken_calls())?;
    let runtime = build_runtime().map_err(describe)?;
    let talked = runtime.block_on(send_broken_calls(secrets, &calls));
    let broken_talk = talked.map_err(describe)?;
    world.words_told = Some(broken_talk.words_told);
    world.broken_talk = Some(broken_talk);
    Ok(())
}

fn check_nothing_learned(
    world: &mut LinkWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let talk = world.broken_talk.as_ref().ok_or("no stranger called")?;
    for refusal in &talk.refusals {
        if refusal.len() > LONGEST_REFUSAL {
            return Err(format!("{} bytes came back", refusal.len()));
        }
        for key in &talk.hidden_keys {
            require_absent(refusal, key)?;
        }
    }
    Ok(())
}

fn check_told(
    world: &LinkWorld,
    expected: [[bool; 2]; 2],
) -> Result<(), String> {
    match world.words_told {
        Some(told) if told == expected => Ok(()),
        told => Err(format!("before and after were told {told:?}")),
    }
}

fn check_words_pass(
    world: &mut LinkWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    check_told(world, [[true, true], [true, true]])
}

fn check_nothing_passes(
    world: &mut LinkWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    check_told(world, [[true, true], [false, false]])
}

fn open_everything(
    world: &mut LinkWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    if world.roles.is_empty() {
        return Err("there are no two machines yet".to_owned());
    }
    world.plan.trick = Trick::None;
    Ok(())
}

fn change_everything(
    world: &mut LinkWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    world.plan.trick = Trick::Change {
        position: draw(any::<usize>())?,
        difference: draw(1..=EVERY_BIT)?,
    };
    Ok(())
}

fn check_through_relay(
    world: &mut LinkWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let link_kind = match world.moved_link_kind {
        Some(link_kind) => link_kind,
        None => world.require_linked()?,
    };
    if link_kind == RunnerLink::OtherNetwork {
        return Ok(());
    }
    Err(format!("the link is {link_kind:?}"))
}

fn check_relay_idle(
    world: &mut LinkWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    match world.meeting()?.carried_letters.len() {
        0 => Ok(()),
        count => Err(format!("the relay carried {count} letters")),
    }
}

fn read_carried_letters(world: &LinkWorld) -> Result<&[Vec<u8>], String> {
    let letters = &world.meeting()?.carried_letters;
    if letters.is_empty() {
        return Err("the relay carried nothing".to_owned());
    }
    Ok(letters)
}

fn check_no_word_found(
    world: &mut LinkWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    for letter in read_carried_letters(world)? {
        for word in &world.plan.words {
            require_absent(letter, word.as_bytes())?;
        }
    }
    Ok(())
}

fn check_no_key_found(
    world: &mut LinkWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    for letter in read_carried_letters(world)? {
        for address in &world.meeting()?.addresses {
            require_absent(letter, &address.endpoint_public_key)?;
            require_absent(letter, &address.door_public_key)?;
        }
    }
    Ok(())
}

pub const RELAY_STEPS: &[StepDefinition<LinkWorld>] = &[
    StepDefinition {
        pattern: "{string} and {string} are linked on one network",
        handler: name_pair,
    },
    StepDefinition {
        pattern: "{string} and {string} are linked across two networks",
        handler: name_pair,
    },
    StepDefinition {
        pattern: "{string} moves to another network",
        handler: move_away_while_linked,
    },
    StepDefinition {
        pattern: "the user revokes {string}",
        handler: revoke_while_linked,
    },
    StepDefinition {
        pattern: "the machine {string} calls {string} through the relay",
        handler: call_through_relay,
    },
    StepDefinition {
        pattern: "the machine {string} sends broken calls to {string} \
                  through the relay",
        handler: send_broken_calls_through_relay,
    },
    StepDefinition {
        pattern: "{string} learns at most that something is there",
        handler: check_nothing_learned,
    },
    StepDefinition {
        pattern: "words still pass between {string} and {string}",
        handler: check_words_pass,
    },
    StepDefinition {
        pattern: "nothing more passes between {string} and {string}",
        handler: check_nothing_passes,
    },
    StepDefinition {
        pattern: "a hostile relay opens everything it carries",
        handler: open_everything,
    },
    StepDefinition {
        pattern: "a hostile relay changes every message it carries",
        handler: change_everything,
    },
    StepDefinition {
        pattern: "the connection goes through the relay",
        handler: check_through_relay,
    },
    StepDefinition {
        pattern: "the relay carried nothing",
        handler: check_relay_idle,
    },
    StepDefinition {
        pattern: "the relay finds no word of the two machines",
        handler: check_no_word_found,
    },
    StepDefinition {
        pattern: "the relay finds neither machine's key",
        handler: check_no_key_found,
    },
];
