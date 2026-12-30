use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;
use serde_json::json;

use crate::support::requirements::listed_runners::{
    wait_for_runner_offline, wait_for_runner_online,
};
use crate::support::requirements::machine_roles_steps::observe_named_machine;
use crate::support::requirements::machine_roles_world::MachineRolesWorld;
use crate::support::requirements::runners_steps::captured;

const RUNNER_ROLE: &str = "runner";
const ALREADY_PAIRED_REFUSAL: &str = "this device is already paired as ";
const REVOKED_REFUSAL: &str = "the device has been revoked";

fn pair_online_machine(
    world: &mut MachineRolesWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let machine_name = captured(captures, 0)?;
    world.fleet()?.pair_runner(&machine_name)?;
    let device_id = world.device_id_of(&machine_name)?;
    wait_for_runner_online(world.fleet()?, &device_id)
}

fn pair_machine_and_lose_its_data(
    world: &mut MachineRolesWorld,
    captures: &StepCaptures,
    table: &DataTable,
) -> Result<(), String> {
    pair_online_machine(world, captures, table)?;
    let machine_name = captured(captures, 0)?;
    let lost_registration =
        world
            .fleet()?
            .runners
            .remove(&machine_name)
            .map(|mut runner| {
                runner.kill();
                runner
            });
    world.lost_registration = lost_registration;
    Ok(())
}

fn try_to_pair_once_more(
    world: &mut MachineRolesWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let machine_name = observe_named_machine(world, captures)?;
    let fleet = world.fleet()?;
    let paired = fleet.runner(&machine_name)?;
    let attempt =
        fleet.start_joining_again(&machine_name, RUNNER_ROLE, paired);
    world.pairing_refusal = attempt.err();
    Ok(())
}

fn check_pairing_refused_naming(
    world: &mut MachineRolesWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let machine_name = captured(captures, 0)?;
    let expected_refusal = format!("{ALREADY_PAIRED_REFUSAL}{machine_name}");
    let refusal = world
        .pairing_refusal
        .as_ref()
        .ok_or("the second pairing was accepted")?;
    if !refusal.contains(&expected_refusal) {
        return Err(format!("the pairing was refused with {refusal}"));
    }
    Ok(())
}

fn pair_reinstalled_machine(
    world: &mut MachineRolesWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    world.start_observing();
    let machine_name = captured(captures, 0)?;
    let lost = world
        .lost_registration
        .take()
        .ok_or_else(|| format!("{machine_name} still has its app data"))?;
    let fleet = world.fleet()?;
    wait_for_runner_offline(fleet, &lost.device_id)?;

    let pending =
        fleet.start_joining_again(&machine_name, RUNNER_ROLE, &lost)?;
    let workspace_id = fleet.workspace_id.clone();
    fleet.approve_join(pending, &workspace_id)?;
    world.lost_registration = Some(lost);
    Ok(())
}

fn check_listed_once(
    world: &mut MachineRolesWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let machine_name = captured(captures, 0)?;
    let mut listed_count = 0;
    for listed in world.list_devices()? {
        let device = &listed["device"];
        if device["name"] == machine_name && device["revoked"] == false {
            listed_count += 1;
        }
    }
    if listed_count != 1 {
        return Err(format!("{machine_name} is listed {listed_count} times"));
    }
    Ok(())
}

fn check_old_registration_refused(
    world: &mut MachineRolesWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let lost = world
        .lost_registration
        .take()
        .ok_or("no registration was replaced")?;
    let mut old_process = world.fleet()?.start_process_of(&lost)?;
    match old_process.run(&json!({ "command": "list_devices" })) {
        Err(refusal) if refusal.contains(REVOKED_REFUSAL) => Ok(()),
        outcome => Err(format!("the old registration got {outcome:?}")),
    }
}

pub const REGISTRATION_STEPS: &[StepDefinition<MachineRolesWorld>] = &[
    StepDefinition {
        pattern: "{string} is paired and online",
        handler: pair_online_machine,
    },
    StepDefinition {
        pattern: "{string} is paired and lost its app data",
        handler: pair_machine_and_lose_its_data,
    },
    StepDefinition {
        pattern: "{string} tries to pair once more",
        handler: try_to_pair_once_more,
    },
    StepDefinition {
        pattern: "the pairing is refused naming {string}",
        handler: check_pairing_refused_naming,
    },
    StepDefinition {
        pattern: "{string} is paired again",
        handler: pair_reinstalled_machine,
    },
    StepDefinition {
        pattern: "the list shows {string} once",
        handler: check_listed_once,
    },
    StepDefinition {
        pattern: "its old registration no longer works",
        handler: check_old_registration_refused,
    },
];
