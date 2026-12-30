use std::collections::BTreeMap;

use agon_modules::devices::{Letter, SendTime};
use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;
use proptest::prelude::*;

use crate::link::doorkeeper_properties::attacked_town::AttackedTown;
use crate::link::doorkeeper_properties::held_back_greeting::HeldBackGreeting;
use crate::link::doorkeeper_properties::post_town::{HOME, LAPTOP};
use crate::link::doorkeeper_properties::station::{MINUTE, SECOND};
use crate::link::machine_scenarios::{
    any_machine_names, describe, run_scenarios, written_names,
};

const DOORKEEPER_TAG: &str = "@doorkeeper";
const SCENARIO_CASES: u32 = 2;
const ATTACK_TIME: SendTime = 10 * SECOND;
const WATCHED_TIME: SendTime = 2 * SECOND;

#[derive(Debug, Default)]
struct AttackWorld {
    readers: BTreeMap<String, usize>,
    town: Option<AttackedTown>,
    held_back: Option<HeldBackGreeting>,
    answers: Option<Vec<Letter>>,
}

impl AttackWorld {
    fn town(&mut self) -> Result<&mut AttackedTown, String> {
        self.town.as_mut().ok_or("no town was built".to_owned())
    }
}

fn link_two(
    world: &mut AttackWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    world.readers = BTreeMap::from([
        (captures.texts[0].clone(), LAPTOP),
        (captures.texts[1].clone(), HOME),
    ]);
    world.town = Some(AttackedTown::link_two(0)?);
    Ok(())
}

fn copy_every_message(
    world: &mut AttackWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    if world.town.is_none() {
        world.town = Some(AttackedTown::link_two(0)?);
    }
    let town = world.town()?;
    town.gather_strangers()?;
    town.talk_for(ATTACK_TIME).map_err(describe)
}

fn check_every_word_heard(
    world: &mut AttackWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let reader = *world
        .readers
        .get(&captures.texts[1])
        .ok_or("nobody of that name is linked")?;
    world.town()?.require_all_heard(reader)
}

fn change_address(
    world: &mut AttackWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    world.town()?.move_laptop()
}

fn link_with_a_wrong_clock(
    world: &mut AttackWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let clock_error = captures.numbers[0] * MINUTE;
    world.town = Some(AttackedTown::link_two(clock_error)?);
    Ok(())
}

fn set_the_clock_right(
    world: &mut AttackWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    world.town()?.set_clock_right().map_err(describe)
}

fn check_linked_again(
    world: &mut AttackWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let allowed_time = captures.numbers[0] * SECOND;
    let town = world.town()?;
    town.talk_for(allowed_time).map_err(describe)?;
    town.forget_what_was_said();
    town.talk_for(WATCHED_TIME).map_err(describe)?;
    town.require_all_heard(LAPTOP)?;
    town.require_all_heard(HOME)
}

fn record_the_first_message(
    world: &mut AttackWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    world.held_back = Some(HeldBackGreeting::record()?);
    Ok(())
}

fn send_the_recording(
    world: &mut AttackWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let held_back = world.held_back.as_mut().ok_or("nothing was recorded")?;
    let answers = held_back.send_after(captures.numbers[0]);
    world.answers = Some(answers.map_err(describe)?);
    Ok(())
}

fn check_no_answer(
    world: &mut AttackWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    match &world.answers {
        Some(answers) if answers.is_empty() => Ok(()),
        answers => Err(format!("the listener got {answers:?}")),
    }
}

const ATTACK_STEPS: &[StepDefinition<AttackWorld>] = &[
    StepDefinition {
        pattern: "{string} and {string} are linked",
        handler: link_two,
    },
    StepDefinition {
        pattern: "a stranger sends copies of every message from many \
                  addresses",
        handler: copy_every_message,
    },
    StepDefinition {
        pattern: "every word of {string} still reaches {string}",
        handler: check_every_word_heard,
    },
    StepDefinition {
        pattern: "the network gives {string} a new address",
        handler: change_address,
    },
    StepDefinition {
        pattern: "the clock of {string} was {int} minutes ahead",
        handler: link_with_a_wrong_clock,
    },
    StepDefinition {
        pattern: "the clock is set right and the app on {string} starts \
                  again",
        handler: set_the_clock_right,
    },
    StepDefinition {
        pattern: "{string} is linked to {string} again within {int} seconds",
        handler: check_linked_again,
    },
    StepDefinition {
        pattern: "a listener recorded the first message of {string} to \
                  {string}",
        handler: record_the_first_message,
    },
    StepDefinition {
        pattern: "the listener sends the same message {int} minutes later",
        handler: send_the_recording,
    },
    StepDefinition {
        pattern: "the listener gets no answer",
        handler: check_no_answer,
    },
];

#[test]
fn attack_scenarios_pass() -> Result<(), String> {
    run_scenarios(DOORKEEPER_TAG, ATTACK_STEPS, &written_names())
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(SCENARIO_CASES))]

    #[test]
    fn test_attack_scenarios_property_pass_in_any_town(
        names in any_machine_names(),
    ) {
        let outcome = run_scenarios(DOORKEEPER_TAG, ATTACK_STEPS, &names);

        prop_assert_eq!(outcome, Ok(()));
    }
}
