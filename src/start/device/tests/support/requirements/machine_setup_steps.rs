use std::collections::BTreeMap;

use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;
use serde_json::{Value, json};

use crate::support::json_text::read_text;
use crate::support::requirements::machine_roles_world::MachineRolesWorld;
use crate::support::requirements::machine_setup_process::{
    SETUP_LIMIT, SetupProcess, SetupRequest,
};
use crate::support::requirements::runners_steps::captured;
use crate::support::waiting::wait_for;

const UNNAMED_MACHINE: &str = "new-machine";
const WORDS_ROLE: &str = "Runner";
const WORDS_PREFIX: &str = "Fingerprint words: ";
const FINGERPRINT_WORD_COUNT: usize = 4;
const INHERITED_VARIABLES: [&str; 2] = ["PATH", "HOME"];
const SSH_VARIABLES: [(&str, &str); 3] = [
    ("SSH_CONNECTION", "192.0.2.10 52000 192.0.2.20 22"),
    ("SSH_CLIENT", "192.0.2.10 52000 22"),
    ("TERM", "dumb"),
];
const CLIENT_ONLY_DEVICE_COUNT: usize = 1;

fn inherit_environment() -> BTreeMap<String, String> {
    let mut environment = BTreeMap::new();
    for name in INHERITED_VARIABLES {
        if let Ok(variable) = std::env::var(name) {
            environment.insert(name.to_owned(), variable);
        }
    }
    environment
}

fn reach_over_ssh_without_screen(
    world: &mut MachineRolesWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let machine_name = captured(captures, 0)?;
    let mut environment = inherit_environment();
    for (name, variable) in SSH_VARIABLES {
        environment.insert(name.to_owned(), variable.to_owned());
    }
    world
        .machine_environments
        .insert(machine_name.clone(), environment);
    world.installed_machine = Some(machine_name);
    world.fleet()?;
    Ok(())
}

pub fn start_setup_on(
    world: &mut MachineRolesWorld,
    machine_name: &str,
    role_word: &str,
) -> Result<(), String> {
    world.start_observing();
    let session = world.fleet()?.start_pairing_session()?;
    world.pairing_code = Some(session["code"].clone());
    start_setup_with_shown_code(world, machine_name, role_word)
}

pub fn start_setup_with_shown_code(
    world: &mut MachineRolesWorld,
    machine_name: &str,
    role_word: &str,
) -> Result<(), String> {
    let server_address = world.fleet()?.server.address.clone();
    let shown_code = world.pairing_code.clone().unwrap_or_default();
    let code = read_text(&shown_code, "")?;

    let environment = world
        .machine_environments
        .get(machine_name)
        .cloned()
        .unwrap_or_else(inherit_environment);
    let data_folder = world.machine_folder(machine_name)?.path().to_owned();
    let request = SetupRequest {
        data_folder: &data_folder,
        role_word,
        device_name: machine_name,
        code: &code,
        server_address: &server_address,
        environment: &environment,
    };
    world.setup_process = Some(SetupProcess::start(&request)?);
    Ok(())
}

fn run_setup_with_role(
    world: &mut MachineRolesWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let machine_name = world
        .installed_machine
        .clone()
        .unwrap_or_else(|| UNNAMED_MACHINE.to_owned());
    start_setup_on(world, &machine_name, &captured(captures, 0)?)
}

fn run_setup_on_machine(
    world: &mut MachineRolesWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    start_setup_on(world, &captured(captures, 0)?, WORDS_ROLE)
}

fn read_pairing_request(
    world: &mut MachineRolesWorld,
) -> Result<Value, String> {
    let code = world.pairing_code.clone().ok_or("no pairing was started")?;
    let fleet = world.fleet()?;
    fleet.run(&json!({ "command": "pairing_request", "code": code }))
}

pub fn wait_for_joining_words(
    world: &mut MachineRolesWorld,
    machine_name: &str,
) -> Result<Vec<Value>, String> {
    let description = format!("{machine_name} to show its words");
    wait_for(SETUP_LIMIT, &description, || {
        let request = read_pairing_request(world)?;
        let joining = &request["joining"];
        let words = joining["fingerprint_words"].as_array().cloned();
        let has_words = joining["name"] == machine_name
            && words.as_ref().is_some_and(|words| !words.is_empty());
        Ok(words.filter(|_| has_words))
    })
}

fn approve_on_client(
    world: &mut MachineRolesWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    approve_machine(world, &captured(captures, 0)?)?;
    finish_setup(world)
}

pub fn approve_machine(
    world: &mut MachineRolesWorld,
    machine_name: &str,
) -> Result<(), String> {
    wait_for_joining_words(world, machine_name)?;
    let code = world.pairing_code.clone().ok_or("no pairing was started")?;
    let fleet = world.fleet()?;
    let workspace_id = fleet.workspace_id.clone();
    fleet.run(&json!({
        "command": "approve_pairing",
        "code": code,
        "workspace_ids": [workspace_id],
    }))?;
    Ok(())
}

pub fn finish_setup(world: &mut MachineRolesWorld) -> Result<(), String> {
    let setup = world.setup_process.take().ok_or("no setup is running")?;
    let finished = setup.wait_for_end()?;
    if !finished.succeeded {
        return Err(format!("the setup failed: {}", finished.error_output));
    }
    world.finished_setup = Some(finished);
    Ok(())
}

pub fn name_setup_machine(
    world: &MachineRolesWorld,
) -> Result<String, String> {
    let machine_name = world.machine_folders.keys().next().cloned();
    machine_name.ok_or_else(|| "no setup ran".to_owned())
}

fn pair_client(
    world: &mut MachineRolesWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    world.client_name = Some(captured(captures, 0)?);
    world.fleet()?;
    Ok(())
}

fn check_terminal_words(
    world: &mut MachineRolesWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let client_name = captured(captures, 0)?;
    if world.client_name.as_deref() != Some(client_name.as_str()) {
        return Err(format!("the paired client is not {client_name}"));
    }
    let machine_name = name_setup_machine(world)?;
    let client_words = wait_for_joining_words(world, &machine_name)?;

    let setup = world.setup_process.as_ref().ok_or("no setup is running")?;
    let words_line = setup.wait_for_line_starting_with(WORDS_PREFIX)?;
    let shown_words: Vec<Value> = words_line[WORDS_PREFIX.len()..]
        .split(' ')
        .map(|word| json!(word))
        .collect();
    if shown_words.len() != FINGERPRINT_WORD_COUNT {
        return Err(format!("the terminal shows {words_line}"));
    }
    if shown_words != client_words {
        return Err(format!("{client_name} shows {client_words:?}"));
    }
    Ok(())
}

fn check_failure_names_roles(
    world: &mut MachineRolesWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let setup = world.setup_process.take().ok_or("no setup is running")?;
    let finished = setup.wait_for_end()?;
    if finished.succeeded {
        return Err(format!("the setup succeeded: {}", finished.output));
    }
    for position in 0..captures.texts.len() {
        let role_word = captured(captures, position)?;
        if !finished.error_output.contains(&role_word) {
            let error_output = &finished.error_output;
            return Err(format!(
                "the failure {error_output} lacks {role_word}"
            ));
        }
    }
    world.finished_setup = Some(finished);
    Ok(())
}

fn check_nothing_paired(
    world: &mut MachineRolesWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let devices = world.list_devices()?;
    if devices.len() != CLIENT_ONLY_DEVICE_COUNT {
        return Err(format!("the paired devices are {devices:?}"));
    }
    let request = read_pairing_request(world)?;
    if !request["joining"].is_null() {
        return Err(format!("a device is joining: {request}"));
    }
    Ok(())
}

pub const SETUP_STEPS: &[StepDefinition<MachineRolesWorld>] = &[
    StepDefinition {
        pattern: "{string} has no screen and is reached over SSH",
        handler: reach_over_ssh_without_screen,
    },
    StepDefinition {
        pattern: "the user runs the setup command with the role {string}",
        handler: run_setup_with_role,
    },
    StepDefinition {
        pattern: "the user runs the setup command on {string}",
        handler: run_setup_on_machine,
    },
    StepDefinition {
        pattern: "the user approves {string} on a paired client",
        handler: approve_on_client,
    },
    StepDefinition {
        pattern: "the client {string} is paired",
        handler: pair_client,
    },
    StepDefinition {
        pattern: concat!(
            "the terminal shows the same four fingerprint words ",
            "as {string}",
        ),
        handler: check_terminal_words,
    },
    StepDefinition {
        pattern: "the command fails naming {string}, {string} and {string}",
        handler: check_failure_names_roles,
    },
    StepDefinition {
        pattern: "nothing is paired",
        handler: check_nothing_paired,
    },
];
