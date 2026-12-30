use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;
use serde_json::{Value, json};

use crate::support::requirements::machine_roles_world::{
    MachineRolesWorld, convert_role_word,
};
use crate::support::requirements::runners_steps::captured;

const CLIENT_ROLE: &str = "client";
const ONLY_CLIENT_REFUSAL: &str = "is the only client";
const BUSY_RUNNER_REFUSAL: &str = "is working on a task";

fn describe_role_change(
    world: &mut MachineRolesWorld,
    device_name: &str,
    role_word: &str,
) -> Result<Value, String> {
    let device_id = world.listed_device_id_of(device_name)?;
    Ok(json!({
        "command": "change_device_role",
        "device_id": device_id,
        "role": convert_role_word(role_word)?,
    }))
}

fn change_role_on_client(
    world: &mut MachineRolesWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let device_name = captured(captures, 0)?;
    let role_word = captured(captures, 1)?;
    let client_name = captured(captures, 2)?;
    world.start_observing();
    world.fleet()?.pair_machine(&client_name, CLIENT_ROLE)?;

    let change = describe_role_change(world, &device_name, &role_word)?;
    let fleet = world.fleet()?;
    fleet.run_on_machine(&client_name, &change)?;
    fleet.run_on_machine(&device_name, &json!({ "command": "status" }))?;
    Ok(())
}

fn try_to_change_role(
    world: &mut MachineRolesWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    world.start_observing();
    let device_name = captured(captures, 0)?;
    let role_word = captured(captures, 1)?;
    let change = describe_role_change(world, &device_name, &role_word)?;
    let outcome = world.fleet()?.run(&change);
    world.change_outcome = Some(outcome);
    Ok(())
}

pub fn start_with_only_client(
    world: &mut MachineRolesWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    world.client_name = Some(captured(captures, 0)?);
    let devices = world.list_devices()?;
    if devices.len() != 1 {
        return Err(format!("the paired devices are {devices:?}"));
    }
    Ok(())
}

pub fn check_change_refused_with(
    world: &MachineRolesWorld,
    expected_refusal: &str,
) -> Result<(), String> {
    match &world.change_outcome {
        Some(Err(refusal)) if refusal.contains(expected_refusal) => Ok(()),
        Some(outcome) => Err(format!("the change ended as {outcome:?}")),
        None => Err("nothing was changed".to_owned()),
    }
}

fn check_change_refused(
    world: &mut MachineRolesWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    check_change_refused_with(world, ONLY_CLIENT_REFUSAL)
}

fn check_change_refused_naming(
    world: &mut MachineRolesWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let device_name = captured(captures, 0)?;
    let expected_refusal = format!("{device_name} {BUSY_RUNNER_REFUSAL}");
    check_change_refused_with(world, &expected_refusal)
}

fn check_still_client(
    world: &mut MachineRolesWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let device_name = captured(captures, 0)?;
    let role = world.find_paired_role(&device_name)?;
    if role != CLIENT_ROLE {
        return Err(format!("{device_name} is now {role}"));
    }
    Ok(())
}

fn start_agent_on_machine(
    world: &mut MachineRolesWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    world.check_machine_takes_runs(&captured(captures, 0)?)
}

pub const ROLE_CHANGE_STEPS: &[StepDefinition<MachineRolesWorld>] = &[
    StepDefinition {
        pattern: concat!(
            "the user changes the role of {string} to {string} ",
            "on {string}",
        ),
        handler: change_role_on_client,
    },
    StepDefinition {
        pattern: "the user changes the role of {string} to {string}",
        handler: try_to_change_role,
    },
    StepDefinition {
        pattern: "{string} is the only client",
        handler: start_with_only_client,
    },
    StepDefinition {
        pattern: "the change is refused",
        handler: check_change_refused,
    },
    StepDefinition {
        pattern: "the change is refused naming {string}",
        handler: check_change_refused_naming,
    },
    StepDefinition {
        pattern: "{string} is still a client",
        handler: check_still_client,
    },
    StepDefinition {
        pattern: "an agent works on {string}",
        handler: start_agent_on_machine,
    },
];
