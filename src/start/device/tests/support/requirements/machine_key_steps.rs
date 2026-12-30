use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::sync::Arc;

use agon_modules::devices::NodeError;
use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;

use crate::support::error_description::describe;
use crate::support::requirements::chip_machines::{
    ChipMachine, HARDWARE_OR_FILE, OWN_CHIP, PLAIN_FILE,
};
use crate::support::requirements::link_steps::require_name;
use crate::support::requirements::link_world::LinkWorld;
use crate::support::requirements::runners_steps::captured;
use crate::support::requirements::watched_runs::find_listed_device;

const SOFTWARE_KEY_KIND: &str = "software";
const MODE_BITS_OF_OTHERS: u32 = 0o077;

fn note_machine_with_chip(
    world: &mut LinkWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    world.trust.machine_with_chip = Some(captured(captures, 0)?);
    Ok(())
}

fn start_with_plain_file_key(
    world: &mut LinkWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let name = captured(captures, 0)?;
    let noted = world.trust.machine_with_chip.clone().unwrap_or_default();
    require_name(&name, &noted)?;
    let machine =
        ChipMachine::start(&name, PLAIN_FILE, Some(Arc::new(OWN_CHIP)))?;
    world.trust.asking_machine = Some(machine);
    Ok(())
}

fn start_machine_without_chip(
    world: &mut LinkWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let name = captured(captures, 0)?;
    let machine = ChipMachine::start(&name, HARDWARE_OR_FILE, None)?;
    world.trust.asking_machine = Some(machine);
    Ok(())
}

fn take_asking_machine(world: &mut LinkWorld) -> Result<ChipMachine, String> {
    let machine = world.trust.asking_machine.take();
    machine.ok_or_else(|| "no machine was started".to_owned())
}

pub fn take_named_machine(
    world: &mut LinkWorld,
    captures: &StepCaptures,
) -> Result<ChipMachine, String> {
    let machine = take_asking_machine(world)?;
    require_name(&captured(captures, 0)?, &machine.name)?;
    Ok(machine)
}

fn ask_to_pair(
    world: &mut LinkWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let mut machine = take_named_machine(world, captures)?;
    let outcome = machine.pair(world.fleet()?);
    world.trust.pairing_outcome = Some(outcome);
    world.trust.asking_machine = Some(machine);
    Ok(())
}

fn check_pairing_refused(
    world: &mut LinkWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let machine = take_asking_machine(world)?;
    let expected_refusal = NodeError::PlainFileKeyRefused.to_string();
    let outcome = world.trust.pairing_outcome.clone();
    if outcome != Some(Err(expected_refusal)) {
        return Err(format!("the pairing ended as {outcome:?}"));
    }
    let listed = find_listed_device(world.fleet()?, "name", &machine.name)?;
    if listed.is_some() {
        return Err(format!("{} is paired", machine.name));
    }
    Ok(())
}

fn check_paired_with_protected_file(
    world: &mut LinkWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let machine = take_named_machine(world, captures)?;
    let outcome = world.trust.pairing_outcome.clone();
    outcome.ok_or("no machine asked to pair")??;
    let key_kind = machine.read_key_kind(world.fleet()?)?;
    require_name(&key_kind, SOFTWARE_KEY_KIND)?;

    let key_file = fs::metadata(machine.plain_key_path()).map_err(describe)?;
    let mode = key_file.permissions().mode();
    if mode & MODE_BITS_OF_OTHERS != 0 {
        return Err(format!("others can use the key file: {mode:o}"));
    }
    Ok(())
}

pub const MACHINE_KEY_STEPS: &[StepDefinition<LinkWorld>] = &[
    StepDefinition {
        pattern: "the machine {string} has secure hardware",
        handler: note_machine_with_chip,
    },
    StepDefinition {
        pattern: "{string} keeps its key in a plain file",
        handler: start_with_plain_file_key,
    },
    StepDefinition {
        pattern: "the machine {string} has no secure hardware",
        handler: start_machine_without_chip,
    },
    StepDefinition {
        pattern: "{string} asks to pair",
        handler: ask_to_pair,
    },
    StepDefinition {
        pattern: "the pairing is refused",
        handler: check_pairing_refused,
    },
    StepDefinition {
        pattern: "{string} is paired with its key in a protected file",
        handler: check_paired_with_protected_file,
    },
];
