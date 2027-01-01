use std::fs;

use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::{
    StepDefinition, run_tagged_scenarios,
};
use orchestration_requirements::step_pattern::StepCaptures;
use serde_json::{Value, json};

use crate::support::error_description::describe;
use crate::support::requirements::app_opening_steps::APP_OPENING_STEPS;
pub use crate::support::requirements::bound_features::MACHINE_ROLES_FEATURE;
use crate::support::requirements::bound_features::{
    CLI_TAG, RUNNER_TAG, SERVER_TAG, load_bound_rules,
};
use crate::support::requirements::device_registration_steps::REGISTRATION_STEPS;
use crate::support::requirements::interrupted_setup_steps::INTERRUPTED_SETUP_STEPS;
use crate::support::requirements::last_client_steps::LAST_CLIENT_STEPS;
use crate::support::requirements::listed_runners::wait_for_runner_online;
use crate::support::requirements::machine_roles_world::{
    MachineRolesWorld, convert_role_word,
};
use crate::support::requirements::machine_setup_steps::SETUP_STEPS;
use crate::support::requirements::role_change_steps::ROLE_CHANGE_STEPS;
use crate::support::requirements::runners_steps::captured;
use crate::support::requirements::second_start_steps::SECOND_START_STEPS;
use crate::support::requirements::setup_answer_steps::SETUP_ANSWER_STEPS;

const ACCOUNT_FILE_NAME: &str = "account.json";
const CLAIMED_ROLE: &str = "client";
const CLIENT_ONLY_REFUSAL: &str = "only a client device";

pub fn observe_named_machine(
    world: &mut MachineRolesWorld,
    captures: &StepCaptures,
) -> Result<String, String> {
    world.start_observing();
    captured(captures, 0)
}

fn install_app(
    world: &mut MachineRolesWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    world.installed_machine = Some(captured(captures, 0)?);
    world.fleet()?;
    Ok(())
}

fn choose_role_and_pair(
    world: &mut MachineRolesWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    world.start_observing();
    let role = convert_role_word(&captured(captures, 0)?)?;
    world.fleet()?.pair_machine(&captured(captures, 1)?, role)
}

fn pair_or_check_role(
    world: &mut MachineRolesWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let machine_name = captured(captures, 0)?;
    let role = convert_role_word(&captured(captures, 1)?)?;
    if !world.is_observing() {
        world.fleet()?.pair_machine(&machine_name, role)?;
        world.last_paired_machine = Some(machine_name);
        return Ok(());
    }
    let paired_role = world.find_paired_role(&machine_name)?;
    if paired_role != role {
        return Err(format!("{machine_name} is paired as {paired_role}"));
    }
    Ok(())
}

fn check_takes_runs(
    world: &mut MachineRolesWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    world.check_machine_takes_runs(&captured(captures, 0)?)
}

fn check_takes_no_runs(
    world: &mut MachineRolesWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    world.check_machine_takes_no_runs(&captured(captures, 0)?)
}

fn rewrite_role_in_account(account_text: &str) -> Result<String, String> {
    let mut account: Value =
        serde_json::from_str(account_text).map_err(describe)?;
    let role = account
        .pointer_mut("/device/role")
        .ok_or("the account names no role")?;
    *role = json!(CLAIMED_ROLE);
    Ok(account.to_string())
}

fn claim_to_be_client(
    world: &mut MachineRolesWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let machine_name = observe_named_machine(world, captures)?;
    let fleet = world.fleet()?;
    let account_path = fleet
        .runner_data_folder(&machine_name)?
        .join(ACCOUNT_FILE_NAME);
    let account_text = fs::read_to_string(&account_path).map_err(describe)?;
    fleet.runner_mut(&machine_name)?.kill();
    let claimed_account = rewrite_role_in_account(&account_text)?;
    fs::write(&account_path, claimed_account).map_err(describe)?;

    fleet.restart_machine(&machine_name)?;
    let claim = json!({ "command": "start_pairing" });
    let outcome = fleet.run_on_machine(&machine_name, &claim);
    world.claim_outcome = Some(outcome);
    Ok(())
}

fn check_claim_refused(
    world: &mut MachineRolesWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    match &world.claim_outcome {
        Some(Err(refusal)) if refusal.contains(CLIENT_ONLY_REFUSAL) => Ok(()),
        Some(outcome) => Err(format!("the claim ended as {outcome:?}")),
        None => Err("nothing claimed to be a client".to_owned()),
    }
}

fn close_window_and_log_in_again(
    world: &mut MachineRolesWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    world.start_observing();
    let machine_name = world
        .last_paired_machine
        .clone()
        .ok_or("no machine is paired")?;
    let fleet = world.fleet()?;
    fleet.runner_mut(&machine_name)?.kill();
    fleet.restart_machine(&machine_name)
}

fn check_runner_online_and_taking_runs(
    world: &mut MachineRolesWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let machine_name = captured(captures, 0)?;
    let device_id = world.device_id_of(&machine_name)?;
    wait_for_runner_online(world.fleet()?, &device_id)?;
    world.check_machine_takes_runs(&machine_name)
}

pub const ROLE_STEPS: &[StepDefinition<MachineRolesWorld>] = &[
    StepDefinition {
        pattern: "the app was just installed on {string}",
        handler: install_app,
    },
    StepDefinition {
        pattern: "the user chooses {string} and pairs {string}",
        handler: choose_role_and_pair,
    },
    StepDefinition {
        pattern: "{string} is paired as {string}",
        handler: pair_or_check_role,
    },
    StepDefinition {
        pattern: "{string} takes runs",
        handler: check_takes_runs,
    },
    StepDefinition {
        pattern: "{string} takes no runs",
        handler: check_takes_no_runs,
    },
    StepDefinition {
        pattern: "{string} claims to be a client",
        handler: claim_to_be_client,
    },
    StepDefinition {
        pattern: "the claim is refused",
        handler: check_claim_refused,
    },
    StepDefinition {
        pattern: "the user closes the app window and the app opens at the \
                  next login",
        handler: close_window_and_log_in_again,
    },
    StepDefinition {
        pattern: "the runner on {string} is online and takes runs",
        handler: check_runner_online_and_taking_runs,
    },
];

pub fn list_machine_role_steps() -> Vec<StepDefinition<MachineRolesWorld>> {
    let step_tables = [
        ROLE_STEPS,
        APP_OPENING_STEPS,
        SETUP_STEPS,
        INTERRUPTED_SETUP_STEPS,
        SETUP_ANSWER_STEPS,
        ROLE_CHANGE_STEPS,
        LAST_CLIENT_STEPS,
        REGISTRATION_STEPS,
        SECOND_START_STEPS,
    ];
    let mut steps = Vec::new();
    for step_table in step_tables {
        for step in step_table {
            steps.push(StepDefinition {
                pattern: step.pattern,
                handler: step.handler,
            });
        }
    }
    steps
}

fn run_machine_role_scenarios(tag: &str) -> Result<(), String> {
    let feature = load_bound_rules(MACHINE_ROLES_FEATURE)?;
    let steps = list_machine_role_steps();
    run_tagged_scenarios(&feature, tag, &steps, MachineRolesWorld::default)
        .map_err(describe)
}

#[test]
fn machine_roles_server_scenarios_pass() -> Result<(), String> {
    run_machine_role_scenarios(SERVER_TAG)
}

#[test]
fn machine_roles_runner_scenarios_pass() -> Result<(), String> {
    run_machine_role_scenarios(RUNNER_TAG)
}

#[test]
fn machine_roles_cli_scenarios_pass() -> Result<(), String> {
    run_machine_role_scenarios(CLI_TAG)
}
