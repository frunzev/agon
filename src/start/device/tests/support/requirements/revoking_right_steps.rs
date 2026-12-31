use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;
use serde_json::json;

use crate::support::changing_group::revoke_on;
use crate::support::requirements::key_change_steps::{change_of, group_of};
use crate::support::requirements::runners_steps::captured;
use crate::support::requirements::secure_world::SecureWorld;

fn try_to_revoke_on(
    world: &mut SecureWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let change = change_of(world)?;
    let group = &change.group;
    let target = group.find_member(&captured(captures, 0)?)?;
    let caller = group.find_member(&captured(captures, 1)?)?;
    let caller = &group.members[caller].device;
    let outcome = revoke_on(caller, &group.members[target].device_id);
    change.refused_with = outcome.err();
    Ok(())
}

fn take_out_on(
    world: &mut SecureWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let group = group_of(world)?;
    let position = group.find_member(&captured(captures, 0)?)?;
    group.take_out_on(position, &captured(captures, 1)?)
}

fn create_own_workspace(
    world: &mut SecureWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let group = group_of(world)?;
    let creator = group.find_member(&captured(captures, 0)?)?;
    group.members[creator].device.run(&json!({
        "command": "create_workspace",
        "name": captured(captures, 1)?,
    }))?;
    Ok(())
}

fn check_refused(
    world: &mut SecureWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let reason = captured(captures, 0)?;
    match &change_of(world)?.refused_with {
        Some(refusal) if refusal.contains(&reason) => Ok(()),
        outcome => Err(format!("the revocation ended with {outcome:?}")),
    }
}

fn check_still_let_in(
    world: &mut SecureWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let device_name = captured(captures, 0)?;
    let group = group_of(world)?;
    let member = &group.members[group.find_member(&device_name)?];
    member.device.run(&json!({ "command": "list_devices" }))?;
    Ok(())
}

pub const REVOKING_RIGHT_STEPS: &[StepDefinition<SecureWorld>] = &[
    StepDefinition {
        pattern: "the user revokes {string} on {string}",
        handler: try_to_revoke_on,
    },
    StepDefinition {
        pattern: "the user takes {string} out of the shared workspace on \
                  {string}",
        handler: take_out_on,
    },
    StepDefinition {
        pattern: "{string} creates the workspace {string} for itself alone",
        handler: create_own_workspace,
    },
    StepDefinition {
        pattern: "the revocation is refused with {string}",
        handler: check_refused,
    },
    StepDefinition {
        pattern: "{string} is still let in",
        handler: check_still_let_in,
    },
];
