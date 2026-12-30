use std::fs;
use std::path::Path;
use std::sync::Arc;

use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;
use serde_json::json;

use crate::support::error_description::describe;
use crate::support::requirements::chip_machines::{
    ChipMachine, HARDWARE_OR_FILE, OWN_CHIP,
};
use crate::support::requirements::link_steps::require_name;
use crate::support::requirements::runners_steps::captured;
use crate::support::requirements::secure_world::SecureWorld;

const SECURE_HARDWARE_KEY_KINDS: [&str; 3] =
    ["secure_enclave", "tpm", "strong_box"];
const SECRET_FILE_ENDINGS: [&str; 3] = [".key", ".sealed", ".handle"];
const PRIVATE_KEY_MARK: &str = "PRIVATE KEY";

fn start_machine_with_chip(
    world: &mut SecureWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let name = captured(captures, 0)?;
    let machine =
        ChipMachine::start(&name, HARDWARE_OR_FILE, Some(Arc::new(OWN_CHIP)))?;
    world.chip_machine = Some(machine);
    Ok(())
}

fn take_chip_machine(world: &mut SecureWorld) -> Result<ChipMachine, String> {
    let machine = world.chip_machine.take();
    machine.ok_or_else(|| "no machine has secure hardware".to_owned())
}

fn pair_machine(
    world: &mut SecureWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let mut machine = take_chip_machine(world)?;
    require_name(&captured(captures, 0)?, &machine.name)?;
    machine.pair(world.fleet()?)?;
    world.chip_machine = Some(machine);
    Ok(())
}

fn check_key_in_secure_hardware(
    world: &mut SecureWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let machine = take_chip_machine(world)?;
    let key_kind = machine.read_key_kind(world.fleet()?)?;
    if !SECURE_HARDWARE_KEY_KINDS.contains(&key_kind.as_str()) {
        return Err(format!("the machine was paired with a {key_kind} key"));
    }
    if machine.plain_key_path().exists() {
        return Err("the machine keeps its key in a plain file".to_owned());
    }
    world.chip_machine = Some(machine);
    Ok(())
}

fn is_secret_file(path: &Path) -> bool {
    let name = path.file_name().map(|name| name.to_string_lossy());
    name.is_some_and(|name| {
        SECRET_FILE_ENDINGS
            .iter()
            .any(|ending| name.ends_with(ending))
    })
}

fn list_secret_files(data_folder: &Path) -> Result<Vec<String>, String> {
    let mut secret_files = Vec::new();
    for entry in fs::read_dir(data_folder).map_err(describe)? {
        let path = entry.map_err(describe)?.path();
        if is_secret_file(&path) {
            secret_files.push(path.display().to_string());
        }
    }
    Ok(secret_files)
}

fn describe_secret_marks(secret_path: &str) -> Result<Vec<String>, String> {
    let secret_bytes = fs::read(secret_path).map_err(describe)?;
    let file_name = Path::new(secret_path).file_name();
    let file_name = file_name.ok_or("a secret file has no name")?;
    Ok(vec![
        secret_path.to_owned(),
        file_name.to_string_lossy().into_owned(),
        hex::encode(secret_bytes),
    ])
}

fn check_no_key_file_shown(
    world: &mut SecureWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let machine = take_chip_machine(world)?;
    let mut shown_texts = Vec::new();
    for reply in &machine.pairing_replies {
        shown_texts.push(reply.to_string());
    }
    let status = machine.run(&json!({ "command": "status" }))?;
    shown_texts.push(status.to_string());

    let mut secret_marks = vec![PRIVATE_KEY_MARK.to_owned()];
    for secret_path in list_secret_files(machine.data_folder())? {
        secret_marks.extend(describe_secret_marks(&secret_path)?);
    }
    for shown_text in &shown_texts {
        for mark in &secret_marks {
            if shown_text.contains(mark.as_str()) {
                return Err(format!("the user was shown {mark}"));
            }
        }
    }
    Ok(())
}

pub const KEY_KEEPING_STEPS: &[StepDefinition<SecureWorld>] = &[
    StepDefinition {
        pattern: "the runner {string} has secure hardware",
        handler: start_machine_with_chip,
    },
    StepDefinition {
        pattern: "the runner {string} is paired",
        handler: pair_machine,
    },
    StepDefinition {
        pattern: "its key was made by the app in secure hardware",
        handler: check_key_in_secure_hardware,
    },
    StepDefinition {
        pattern: "no key file was shown to the user",
        handler: check_no_key_file_shown,
    },
];
