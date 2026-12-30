use serde_json::{Value, json};

use crate::support::git_origin::LOCAL_REPOSITORY_ADDRESS;
use crate::support::json_text::read_text;
use crate::support::requirements::fleet::Fleet;
use crate::support::requirements::runners_world::convert_label_to_step_name;

pub const TASK_KIND: &str = "task";
pub const PROJECT_KIND: &str = "project";
pub const WORKFLOW_KIND: &str = "workflow";
const JOB_KIND: &str = "job";
const RULE_KIND: &str = "rule";
pub const SKILL_KIND: &str = "skill";
const WORKSPACE_KIND: &str = "workspace";
const ITEM_DETAILS: &str = "Do what the title says";
const FIRST_STEP_ID: &str = "00000000-0000-0000-0000-000000000001";

pub fn list_command(fleet: &Fleet, kind: &str) -> Value {
    let command = format!("list_{kind}s");
    if kind == WORKSPACE_KIND {
        return json!({ "command": command });
    }
    json!({ "command": command, "workspace_id": fleet.workspace_id })
}

pub fn read_listed_items(kind: &str, listing: &Value) -> Vec<Value> {
    let entries = if kind == TASK_KIND {
        listing["tasks"].as_array()
    } else {
        listing.as_array()
    };
    let field = if kind == JOB_KIND { TASK_KIND } else { kind };
    let mut items = Vec::new();
    for entry in entries.cloned().unwrap_or_default() {
        let item = entry.get(field).unwrap_or(&entry).clone();
        items.push(item);
    }
    items
}

pub fn name_item(kind: &str, label: &str) -> String {
    match kind {
        TASK_KIND | JOB_KIND | RULE_KIND => label.to_owned(),
        _ => convert_label_to_step_name(label),
    }
}

pub fn find_item(
    kind: &str,
    listing: &Value,
    label: &str,
) -> Result<Value, String> {
    let name = name_item(kind, label);
    let mut items = read_listed_items(kind, listing).into_iter();
    let found =
        items.find(|item| item["name"] == name || item["title"] == name);
    found.ok_or_else(|| format!("the {kind} {name} is not in {listing}"))
}

pub fn describe_task(fleet: &Fleet, title: &str, details: &str) -> Value {
    json!({
        "workspace_id": fleet.workspace_id,
        "project_id": fleet.project_id,
        "title": title,
        "details": details,
        "doer": { "kind": "one_agent", "agent": "claude_code" },
        "runs_on": { "kind": "any_free_runner" },
        "agent_place": "local_process",
        "skills": [],
        "uses_automatic_skills": true,
        "approval_policy": null,
    })
}

pub fn describe_step(id: &str, name: &str, task: &str) -> Value {
    json!({
        "id": id,
        "name": name,
        "step_kind": "agent",
        "kind": "claude_code",
        "task": task,
        "runs_on": { "kind": "any_free_runner" },
        "skills": [],
        "uses_automatic_skills": true,
        "approval_policy": null,
        "position": { "horizontal": 0, "vertical": 0 },
    })
}

pub fn describe_repository(address: &str) -> Value {
    json!({
        "address": address,
        "default_branch": "main",
        "agent_access": "read_only",
    })
}

pub fn everywhere() -> Value {
    json!({
        "workspaces": { "kind": "all_workspaces" },
        "projects": { "kind": "all_projects" },
    })
}

pub fn create_command(
    fleet: &Fleet,
    kind: &str,
    label: &str,
) -> Result<Value, String> {
    let name = name_item(kind, label);
    let workspace_id = &fleet.workspace_id;
    match kind {
        TASK_KIND => Ok(json!({
            "command": "create_task",
            "start": "later",
            "task": describe_task(fleet, &name, ITEM_DETAILS),
        })),
        JOB_KIND => Ok(json!({
            "command": "create_job",
            "task": describe_task(fleet, &name, ITEM_DETAILS),
            "schedule": { "every": "day", "at": { "hour": 2, "minute": 0 } },
        })),
        WORKFLOW_KIND => Ok(create_workflow_command(
            fleet,
            &name,
            &[describe_step(FIRST_STEP_ID, "build", ITEM_DETAILS)],
        )),
        SKILL_KIND => Ok(json!({
            "command": "create_skill",
            "workspace_id": workspace_id,
            "name": name,
            "summary": "Shows how to do it",
            "instructions": ITEM_DETAILS,
            "scope": everywhere(),
            "usage": "automatic",
            "improvement": "never",
        })),
        RULE_KIND => Ok(json!({
            "command": "create_rule",
            "workspace_id": workspace_id,
            "title": name,
            "details": "",
            "scope": {
                "workspaces": { "kind": "all_workspaces" },
                "projects": {
                    "kind": "only_projects",
                    "projects": [fleet.project_id],
                },
            },
        })),
        PROJECT_KIND => Ok(json!({
            "command": "create_project",
            "workspace_id": workspace_id,
            "name": name,
            "repositories": [describe_repository(LOCAL_REPOSITORY_ADDRESS)],
            "approval_policy": null,
        })),
        WORKSPACE_KIND => {
            Ok(json!({ "command": "create_workspace", "name": name }))
        }
        _ => Err(format!("Agon knows no {kind}")),
    }
}

pub fn create_workflow_command(
    fleet: &Fleet,
    name: &str,
    steps: &[Value],
) -> Value {
    let mut connections = Vec::new();
    for pair in steps.windows(2) {
        connections.push(json!({
            "from": pair[0]["id"],
            "to": pair[1]["id"],
            "condition": null,
            "round_limit": null,
        }));
    }
    json!({
        "command": "create_workflow",
        "workspace_id": fleet.workspace_id,
        "name": name,
        "availability": { "kind": "all_workspaces" },
        "agents": steps,
        "connections": connections,
    })
}

pub fn delete_command(kind: &str, item: &Value) -> Result<Value, String> {
    let deleted_kind = if kind == JOB_KIND { TASK_KIND } else { kind };
    let id_field = format!("{deleted_kind}_id");
    Ok(json!({
        "command": format!("delete_{deleted_kind}"),
        id_field: read_text(item, "/id")?,
    }))
}
