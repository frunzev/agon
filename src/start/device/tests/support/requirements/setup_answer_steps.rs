use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;

use crate::support::requirements::machine_roles_world::MachineRolesWorld;
use crate::support::requirements::machine_setup_steps::{
    name_setup_machine, wait_for_joining_words,
};
use crate::support::requirements::runners_steps::captured;

const QUESTION_START: &str = "Does the other device show the same words";
const SAME_WORDS: &str = "yes";
const DIFFERENT_WORDS: &str = "no";

fn type_answer(
    world: &mut MachineRolesWorld,
    answer: &str,
) -> Result<(), String> {
    let setup = world.setup_process.as_mut().ok_or("no setup is running")?;
    setup.type_line(answer)
}

fn confirm_words_in_terminal(
    world: &mut MachineRolesWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    type_answer(world, SAME_WORDS)
}

pub fn confirm_shown_words(
    world: &mut MachineRolesWorld,
) -> Result<(), String> {
    let machine_name = name_setup_machine(world)?;
    wait_for_joining_words(world, &machine_name)?;
    type_answer(world, SAME_WORDS)
}

fn answer_that_words_differ(
    world: &mut MachineRolesWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let machine_name = name_setup_machine(world)?;
    wait_for_joining_words(world, &machine_name)?;
    type_answer(world, DIFFERENT_WORDS)
}

fn check_terminal_question(
    world: &mut MachineRolesWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let setup = world.setup_process.as_ref().ok_or("no setup is running")?;
    setup.wait_for_line_starting_with(QUESTION_START)?;
    Ok(())
}

fn check_failed_without_pairing(
    world: &mut MachineRolesWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let machine_name = captured(captures, 0)?;
    let setup = world.setup_process.take().ok_or("no setup is running")?;
    let finished = setup.wait_for_end()?;
    if finished.succeeded {
        return Err(format!("the setup succeeded: {}", finished.output));
    }
    for device in world.list_devices()? {
        if device["device"]["name"] == machine_name {
            return Err(format!("{machine_name} is paired"));
        }
    }
    Ok(())
}

pub const SETUP_ANSWER_STEPS: &[StepDefinition<MachineRolesWorld>] = &[
    StepDefinition {
        pattern: "the user confirms the words in the terminal",
        handler: confirm_words_in_terminal,
    },
    StepDefinition {
        pattern: "the user answers in the terminal that the words differ",
        handler: answer_that_words_differ,
    },
    StepDefinition {
        pattern: "the terminal asks whether the words are the same",
        handler: check_terminal_question,
    },
    StepDefinition {
        pattern: "the command fails and {string} is not paired",
        handler: check_failed_without_pairing,
    },
];
