use std::time::Duration;

use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;
use serde_json::{Value, json};
use tempfile::TempDir;

use crate::support::error_description::describe;
use crate::support::plain_names::make_names_plain;
use crate::support::requirements::backups_world::BackupsWorld;
use crate::support::requirements::runners_steps::captured;
use crate::support::waiting::wait_for;

const ENCRYPTING_LIMIT: Duration = Duration::from_secs(90);
const TASK_TITLE: &str = "Fix login";
const SEALED_LOG: &str = "Encrypted the names in the earlier log";

#[derive(Debug, Default)]
pub struct NamedFolder {
    names: Vec<String>,
    _parent: Option<TempDir>,
}

fn add_folder(
    world: &mut BackupsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let folder_name = captured(captures, 0)?;
    let project_name = captured(captures, 1)?;
    let parent = TempDir::new().map_err(describe)?;
    let host = world.host()?;
    let folder = host.run(&json!({
        "command": "create_local_folder",
        "parent": parent.path(),
        "name": folder_name,
    }))?;
    let listing = list_projects(world)?;
    let listed = listing.as_array().into_iter().flatten();
    let project = listed
        .map(|entry| &entry["project"])
        .find(|project| project["name"] == project_name)
        .ok_or("the project is not listed")?;
    host.run(&json!({
        "command": "create_repository",
        "project_id": project["id"],
        "repository": {
            "address": folder["address"],
            "default_branch": folder["default_branch"],
            "agent_access": "push_after_approval",
        },
    }))?;
    world.named_folder = NamedFolder {
        names: vec![folder_name, project_name, TASK_TITLE.to_owned()],
        _parent: Some(parent),
    };
    Ok(())
}

fn list_projects(world: &BackupsWorld) -> Result<Value, String> {
    world.host()?.run(&json!({
        "command": "list_projects",
        "workspace_id": world.workspace_id()?,
    }))
}

fn leave_names_readable(
    world: &mut BackupsWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let names = world.named_folder.names.clone();
    for machine_name in world.machine_names() {
        world.wait_for_same_copy(&machine_name)?;
    }
    for machine_name in world.machine_names() {
        let machine = world.machine_mut(&machine_name)?;
        machine.stop();
        let mut state = machine.read_server_data()?;
        make_names_plain(&mut state, &machine.copy_keys()?);
        machine.write_server_data(&state)?;
        for name in &names {
            if !state.to_string().contains(name) {
                return Err(format!("{machine_name} never held {name}"));
            }
        }
    }
    Ok(())
}

fn start_both(
    world: &mut BackupsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    world.machine_mut(&captured(captures, 0)?)?.start_again()?;
    world.machine_mut(&captured(captures, 1)?)?.start_again()
}

fn check_no_name_readable(
    world: &mut BackupsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    for position in 0..2 {
        let machine_name = captured(captures, position)?;
        world.wait_for_same_copy(&machine_name)?;
        let machine = world.machine(&machine_name)?;
        let description = format!("{machine_name} to hold no readable name");
        wait_for(ENCRYPTING_LIMIT, &description, || {
            let stored = machine.read_server_data()?.to_string();
            let mut names = world.named_folder.names.iter();
            let is_readable = names.any(|name| stored.contains(name));
            Ok((!is_readable).then_some(()))
        })?;
    }
    Ok(())
}

fn check_names_shown(
    world: &mut BackupsWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let tasks = world.host()?.run(&json!({
        "command": "list_tasks",
        "workspace_id": world.workspace_id()?,
    }))?;
    let shown = format!("{}{tasks}", list_projects(world)?);
    for name in &world.named_folder.names {
        if !shown.contains(name) {
            return Err(format!("{name} is not shown in {shown}"));
        }
    }
    Ok(())
}

fn check_log_tells(
    world: &mut BackupsWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let log = world.host()?.run(&json!({ "command": "list_audit" }))?;
    let text = log.to_string();
    let is_told = text.contains(SEALED_LOG) && text.contains(TASK_TITLE);
    if log["intact"] == true && is_told {
        return Ok(());
    }
    Err(format!("the log is {text}"))
}

pub const HIDDEN_NAME_STEPS: &[StepDefinition<BackupsWorld>] = &[
    StepDefinition {
        pattern: "the user adds the folder {string} to the project {string}",
        handler: add_folder,
    },
    StepDefinition {
        pattern: "both were saved by an earlier version that left names \
                  readable",
        handler: leave_names_readable,
    },
    StepDefinition {
        pattern: "{string} and {string} start with this version",
        handler: start_both,
    },
    StepDefinition {
        pattern: "no copy on {string} or {string} can be searched for them",
        handler: check_no_name_readable,
    },
    StepDefinition {
        pattern: "the user still sees all of them",
        handler: check_names_shown,
    },
    StepDefinition {
        pattern: "the log says that its earlier names were encrypted",
        handler: check_log_tells,
    },
];
