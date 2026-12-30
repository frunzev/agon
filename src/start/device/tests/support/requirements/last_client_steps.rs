use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;
use serde_json::{Value, json};

use crate::support::git_origin::LOCAL_REPOSITORY_ADDRESS;
use crate::support::json_text::read_text;
use crate::support::requirements::fleet::Fleet;
use crate::support::requirements::machine_roles_world::MachineRolesWorld;
use crate::support::requirements::role_change_steps::{
    check_change_refused_with, start_with_only_client,
};
use crate::support::requirements::runners_steps::captured;

const CLIENT_ROLE: &str = "client";
const PROJECT_NAME: &str = "holidays";

fn take_out(
    fleet: &Fleet,
    device_id: &str,
    workspace_id: &str,
) -> Result<Value, String> {
    fleet.run(&json!({
        "command": "remove_device_from_workspace",
        "workspace_id": workspace_id,
        "device_id": device_id,
    }))
}

fn read_own_device_id(
    world: &mut MachineRolesWorld,
) -> Result<String, String> {
    let devices = world.list_devices()?;
    let own_device = devices
        .iter()
        .find(|listed| listed["is_this_device"] == true)
        .ok_or("this device is not listed")?;
    read_text(own_device, "/device/id")
}

fn pair_client_of_another_workspace(
    world: &mut MachineRolesWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    world
        .fleet()?
        .pair_client_elsewhere(&captured(captures, 0)?)
}

fn open_workspace_only_on(
    world: &mut MachineRolesWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let machine_name = captured(captures, 0)?;
    let own_device_id = read_own_device_id(world)?;
    let fleet = world.fleet()?;
    let workspace = fleet.run(&json!({
        "command": "create_workspace",
        "name": captured(captures, 1)?,
    }))?;
    let workspace_id = read_text(&workspace, "/id")?;
    fleet.run(&json!({
        "command": "create_project",
        "workspace_id": workspace_id,
        "name": PROJECT_NAME,
        "repositories": [{
            "address": LOCAL_REPOSITORY_ADDRESS,
            "default_branch": "main",
            "agent_access": "read_only",
        }],
    }))?;
    fleet.pair_machine_into(&machine_name, CLIENT_ROLE, &workspace_id)?;
    take_out(fleet, &own_device_id, &workspace_id)?;
    Ok(())
}

fn try_to_leave_workspace(
    world: &mut MachineRolesWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let device_id = world.listed_device_id_of(&captured(captures, 0)?)?;
    let fleet = world.fleet()?;
    let outcome = take_out(fleet, &device_id, &fleet.workspace_id);
    world.change_outcome = Some(outcome);
    Ok(())
}

fn add_again_on(
    world: &mut MachineRolesWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let device_id = world.device_id_of(&captured(captures, 0)?)?;
    let fleet = world.fleet()?;
    let addition = json!({
        "command": "add_device_to_workspace",
        "workspace_id": fleet.workspace_id,
        "device_id": device_id,
    });
    fleet.run_on_machine(&captured(captures, 1)?, &addition)?;
    Ok(())
}

fn revoke_device(
    world: &mut MachineRolesWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let device_id = world.listed_device_id_of(&captured(captures, 0)?)?;
    world.fleet()?.run(&json!({
        "command": "revoke_device",
        "device_id": device_id,
    }))?;
    Ok(())
}

fn check_refused_with(
    world: &mut MachineRolesWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    check_change_refused_with(world, &captured(captures, 0)?)
}

fn check_still_in_workspace(
    world: &mut MachineRolesWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let device_name = captured(captures, 0)?;
    let workspace_id = json!(world.fleet()?.workspace_id);
    let devices = world.list_devices()?;
    let is_member = devices.iter().any(|listed| {
        let device = &listed["device"];
        let workspaces = device["workspaces"].as_array();
        device["name"] == device_name
            && workspaces.is_some_and(|ids| ids.contains(&workspace_id))
    });
    if !is_member {
        return Err(format!("{device_name} left its workspace"));
    }
    Ok(())
}

fn check_data_still_stored(
    world: &mut MachineRolesWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let workspace_name = captured(captures, 0)?;
    let stored = world.fleet()?.server.read_stored_state()?;
    let workspace = stored
        .workspace_book
        .list()
        .find(|workspace| workspace.name == workspace_name)
        .ok_or_else(|| format!("the workspace {workspace_name} is gone"))?;
    let mut projects = stored.projects.values();
    if !projects.any(|project| project.workspace_id == workspace.id) {
        return Err(format!("the projects of {workspace_name} are gone"));
    }
    Ok(())
}

pub const LAST_CLIENT_STEPS: &[StepDefinition<MachineRolesWorld>] = &[
    StepDefinition {
        pattern: "{string} is the only client of its workspace",
        handler: start_with_only_client,
    },
    StepDefinition {
        pattern: "{string} is a client of another workspace",
        handler: pair_client_of_another_workspace,
    },
    StepDefinition {
        pattern: "only {string} opens the workspace {string}",
        handler: open_workspace_only_on,
    },
    StepDefinition {
        pattern: "the user takes {string} out of its workspace",
        handler: try_to_leave_workspace,
    },
    StepDefinition {
        pattern: "the user adds {string} again on {string}",
        handler: add_again_on,
    },
    StepDefinition {
        pattern: "the user revokes {string}",
        handler: revoke_device,
    },
    StepDefinition {
        pattern: "the change is refused with {string}",
        handler: check_refused_with,
    },
    StepDefinition {
        pattern: "{string} is still in its workspace",
        handler: check_still_in_workspace,
    },
    StepDefinition {
        pattern: "the data of the workspace {string} is still stored",
        handler: check_data_still_stored,
    },
];
