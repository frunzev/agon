use std::thread::sleep;
use std::time::Duration;

use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;

use crate::support::requirements::machine_roles_world::MachineRolesWorld;
use crate::support::requirements::machine_setup_steps::{
    approve_machine, finish_setup, start_setup_on, start_setup_with_shown_code,
};
use crate::support::requirements::runners_steps::captured;
use crate::support::requirements::setup_answer_steps::confirm_shown_words;

const TIME_TO_CONFIRM: Duration = Duration::from_secs(2);

fn interrupt_setup(
    world: &mut MachineRolesWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let machine_name = captured(captures, 0)?;
    let role_word = captured(captures, 1)?;
    start_setup_on(world, &machine_name, &role_word)?;
    confirm_shown_words(world)?;
    sleep(TIME_TO_CONFIRM);
    world.setup_process = None;
    world.interrupted_setup = Some((machine_name, role_word));
    Ok(())
}

fn approve_interrupted_machine(
    world: &mut MachineRolesWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    approve_machine(world, &captured(captures, 0)?)
}

fn read_interrupted_setup(
    world: &MachineRolesWorld,
) -> Result<(String, String), String> {
    let interrupted = world.interrupted_setup.clone();
    interrupted.ok_or_else(|| "no setup was interrupted".to_owned())
}

fn run_again_with_same_code(
    world: &mut MachineRolesWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let (machine_name, role_word) = read_interrupted_setup(world)?;
    start_setup_with_shown_code(world, &machine_name, &role_word)?;
    finish_setup(world)
}

fn run_again_with_new_code(
    world: &mut MachineRolesWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let (machine_name, role_word) = read_interrupted_setup(world)?;
    start_setup_on(world, &machine_name, &role_word)?;
    confirm_shown_words(world)?;
    approve_machine(world, &machine_name)?;
    finish_setup(world)
}

pub const INTERRUPTED_SETUP_STEPS: &[StepDefinition<MachineRolesWorld>] = &[
    StepDefinition {
        pattern: "the setup of {string} as {string} ended before the \
                  approval",
        handler: interrupt_setup,
    },
    StepDefinition {
        pattern: "the user approved {string} on a paired client",
        handler: approve_interrupted_machine,
    },
    StepDefinition {
        pattern: "the user runs the setup command again with the same code",
        handler: run_again_with_same_code,
    },
    StepDefinition {
        pattern: "the user runs the setup command again with a new code",
        handler: run_again_with_new_code,
    },
];
