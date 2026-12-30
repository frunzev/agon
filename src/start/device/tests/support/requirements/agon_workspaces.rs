use serde_json::{Value, json};

use crate::support::git_origin::LOCAL_REPOSITORY_ADDRESS;
use crate::support::json_text::read_text;
use crate::support::requirements::agon_items::{
    TASK_KIND, describe_repository, find_item,
};
use crate::support::requirements::agon_talk::write_note;
use crate::support::requirements::main_agent_world::MainAgentWorld;

#[derive(Clone, Debug)]
pub struct WorkPlace {
    pub workspace_id: String,
    pub project_id: String,
}

#[derive(Debug)]
pub struct WorkspaceTasks {
    pub workspace_id: String,
    pub workspace_name: String,
    pub listing: Value,
}

pub fn create_place(
    run: &mut dyn FnMut(&Value) -> Result<Value, String>,
    workspace_name: &str,
    project_name: &str,
) -> Result<WorkPlace, String> {
    let workspace = run(&json!({
        "command": "create_workspace",
        "name": workspace_name,
    }))?;
    let workspace_id = read_text(&workspace, "/id")?;
    let project = run(&json!({
        "command": "create_project",
        "workspace_id": workspace_id,
        "name": project_name,
        "repositories": [describe_repository(LOCAL_REPOSITORY_ADDRESS)],
        "approval_policy": null,
    }))?;
    Ok(WorkPlace {
        workspace_id,
        project_id: read_text(&project, "/id")?,
    })
}

pub fn list_tasks_everywhere(
    world: &mut MainAgentWorld,
    message: &str,
) -> Result<Vec<WorkspaceTasks>, String> {
    let list_workspaces = json!({ "command": "list_workspaces" });
    let workspaces = world.watch_commands(message, &[list_workspaces])?;
    let mut places = Vec::new();
    let mut look_ups = Vec::new();
    for entry in workspaces[0].as_array().into_iter().flatten() {
        let workspace_id = read_text(entry, "/workspace/id")?;
        look_ups.push(json!({
            "command": "list_tasks",
            "workspace_id": workspace_id,
        }));
        places.push((workspace_id, read_text(entry, "/workspace/name")?));
    }

    let note = write_note(&json!({ "results": workspaces }));
    let listings = world.watch_commands(&note, &look_ups)?;
    let mut workspace_tasks = Vec::new();
    for ((workspace_id, workspace_name), listing) in
        places.into_iter().zip(listings)
    {
        workspace_tasks.push(WorkspaceTasks {
            workspace_id,
            workspace_name,
            listing,
        });
    }
    Ok(workspace_tasks)
}

pub fn describe_listings(everywhere: &[WorkspaceTasks]) -> String {
    let listings: Vec<&Value> =
        everywhere.iter().map(|place| &place.listing).collect();
    write_note(&json!({ "results": listings }))
}

pub fn find_workspace_of(
    everywhere: &[WorkspaceTasks],
    title: &str,
) -> Result<String, String> {
    let place = everywhere
        .iter()
        .find(|place| find_item(TASK_KIND, &place.listing, title).is_ok());
    let place = place.ok_or_else(|| format!("{title} is in no workspace"))?;
    Ok(place.workspace_id.clone())
}
