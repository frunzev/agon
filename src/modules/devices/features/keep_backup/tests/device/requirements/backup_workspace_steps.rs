use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;
use serde_json::json;

use crate::support::requirements::backups_world::BackupsWorld;
use crate::support::requirements::refusals::check_refusal_words;
use crate::support::requirements::runners_steps::captured;

fn take_out_of_workspace(
    world: &mut BackupsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let removal = json!({
        "command": "remove_device_from_workspace",
        "workspace_id": world.workspace_id()?,
    });
    let outcome = world.change_machine(&captured(captures, 0)?, removal);
    world.refusal = outcome.err();
    Ok(())
}

fn check_app_says(
    world: &mut BackupsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    check_refusal_words(world.refusal.as_deref(), captures)
}

fn is_in_workspace(
    world: &BackupsWorld,
    machine_name: &str,
) -> Result<bool, String> {
    let device_id = world.machine(machine_name)?.read_device_id()?;
    let workspace_id = json!(world.workspace_id()?);
    let listed = world.host()?.run(&json!({ "command": "list_devices" }))?;
    let views = listed.as_array().ok_or("the devices are no list")?;
    let view = views
        .iter()
        .find(|view| view["device"]["id"] == device_id)
        .ok_or("the machine is not paired any more")?;
    let workspaces = view["device"]["workspaces"].as_array();
    Ok(workspaces.is_some_and(|ids| ids.contains(&workspace_id)))
}

fn check_still_in_workspace(
    world: &mut BackupsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let machine_name = captured(captures, 0)?;
    if !is_in_workspace(world, &machine_name)? {
        return Err(format!("{machine_name} left its workspace"));
    }
    Ok(())
}

fn check_left_workspace(
    world: &mut BackupsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let machine_name = captured(captures, 0)?;
    if is_in_workspace(world, &machine_name)? {
        return Err(format!("{machine_name} is still in its workspace"));
    }
    Ok(())
}

pub const BACKUP_WORKSPACE_STEPS: &[StepDefinition<BackupsWorld>] = &[
    StepDefinition {
        pattern: "the user takes {string} out of its workspace",
        handler: take_out_of_workspace,
    },
    StepDefinition {
        pattern: "the app says {string}",
        handler: check_app_says,
    },
    StepDefinition {
        pattern: "{string} is still in its workspace",
        handler: check_still_in_workspace,
    },
    StepDefinition {
        pattern: "{string} is no longer in its workspace",
        handler: check_left_workspace,
    },
];
