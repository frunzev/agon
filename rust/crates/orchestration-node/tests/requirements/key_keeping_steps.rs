use std::fs;
use std::path::Path;

use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;
use serde_json::{Value, json};

use crate::fleet_text::describe;
use crate::runners_steps::captured;
use crate::secure_world::SecureWorld;
use crate::watched_runs::find_device_id;

const SECURE_HARDWARE_KEY_KINDS: [&str; 3] =
    ["secure_enclave", "tpm", "strong_box"];
const SECRET_FILE_ENDINGS: [&str; 2] = [".key", ".sealed"];
const PRIVATE_KEY_MARK: &str = "PRIVATE KEY";

fn note_secure_hardware(
    world: &mut SecureWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let machine_name = captured(captures, 0)?;
    world.machines_with_secure_hardware.insert(machine_name);
    world.fleet().map(|_fleet| ())
}

fn pair_runner(
    world: &mut SecureWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let runner_name = captured(captures, 0)?;
    world.fleet()?.pair_runner(&runner_name)?;
    world.paired_runner = Some(runner_name);
    Ok(())
}

fn paired_runner_name(world: &SecureWorld) -> Result<String, String> {
    let paired = world.paired_runner.clone();
    paired.ok_or_else(|| "no runner was paired".to_owned())
}

fn read_listed_key_kind(
    world: &mut SecureWorld,
    runner_name: &str,
) -> Result<String, String> {
    let fleet = world.fleet()?;
    let device_id = find_device_id(fleet, runner_name)?;
    let devices = fleet.run(&json!({ "command": "list_devices" }))?;
    let listed = devices.as_array().cloned().unwrap_or_default();
    let device = listed
        .iter()
        .map(|entry| &entry["device"])
        .find(|device| device["id"] == device_id.as_str())
        .ok_or_else(|| format!("{runner_name} is not listed"))?;
    let key_kind = device["key_kind"].as_str();
    let key_kind = key_kind.ok_or_else(|| format!("{runner_name} has no key"));
    Ok(key_kind?.to_owned())
}

fn check_key_in_secure_hardware(
    world: &mut SecureWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let runner_name = paired_runner_name(world)?;
    if !world.machines_with_secure_hardware.contains(&runner_name) {
        return Err(format!("{runner_name} was given no secure hardware"));
    }
    let key_kind = read_listed_key_kind(world, &runner_name)?;
    if !SECURE_HARDWARE_KEY_KINDS.contains(&key_kind.as_str()) {
        return Err(format!(
            "{runner_name} was paired with a {key_kind} key, not one made \
             in secure hardware"
        ));
    }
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

fn collect_shown_replies(
    world: &mut SecureWorld,
    runner_name: &str,
) -> Result<Vec<String>, String> {
    let fleet = world.fleet()?;
    let status = json!({ "command": "status" });
    let shown_status = fleet.run_on_machine(runner_name, &status)?;
    let runner = fleet.runner(runner_name)?;
    let mut shown_replies: Vec<Value> = runner.pairing_replies.clone();
    shown_replies.push(shown_status);
    let mut shown_texts = Vec::new();
    for reply in shown_replies {
        shown_texts.push(reply.to_string());
    }
    Ok(shown_texts)
}

fn check_no_key_file_shown(
    world: &mut SecureWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let runner_name = paired_runner_name(world)?;
    let shown_texts = collect_shown_replies(world, &runner_name)?;
    let data_folder = world.fleet()?.runner_data_folder(&runner_name)?;
    let mut secret_marks = vec![PRIVATE_KEY_MARK.to_owned()];
    for secret_path in list_secret_files(&data_folder)? {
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
        handler: note_secure_hardware,
    },
    StepDefinition {
        pattern: "the runner {string} is paired",
        handler: pair_runner,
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
