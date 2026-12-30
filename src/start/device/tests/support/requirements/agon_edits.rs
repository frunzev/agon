use serde_json::{Value, json};

use crate::support::requirements::agon_items::{
    TASK_KIND, describe_repository, describe_step, everywhere, find_item,
    list_command,
};
use crate::support::requirements::fleet::Fleet;

const SECOND_STEP_ID: &str = "00000000-0000-0000-0000-000000000002";
const DOCS_REPOSITORY: &str = "github.com/acme/docs";
const ASKING_POLICY: &str = "ask_before_risky_actions";
const PUSHING_ACCESS: &str = "push_after_approval";
const JOB_FIELDS_WITHOUT_PLACE: [&str; 8] = [
    "title",
    "details",
    "doer",
    "runs_on",
    "agent_place",
    "skills",
    "uses_automatic_skills",
    "approval_policy",
];

#[derive(Debug)]
pub struct AgonEdit {
    pub command: Value,
    pub changed_field: &'static str,
    pub changed_to: Value,
}

fn copy_task(fleet: &Fleet, edited_item: &Value) -> Value {
    let mut task = json!({
        "workspace_id": fleet.workspace_id,
        "project_id": fleet.project_id,
    });
    for field in JOB_FIELDS_WITHOUT_PLACE {
        task[field] = edited_item[field].clone();
    }
    task
}

fn extend_text(text: &Value, addition: &str) -> Value {
    json!(format!("{}. {addition}", text.as_str().unwrap_or_default()))
}

fn edit_task(fleet: &Fleet, edited_item: &Value) -> AgonEdit {
    let details = extend_text(&edited_item["details"], "Also cover logout");
    let mut task = copy_task(fleet, edited_item);
    task["details"] = details.clone();
    AgonEdit {
        command: json!({
            "command": "update_task",
            "task_id": edited_item["id"],
            "task": task,
        }),
        changed_field: "/details",
        changed_to: details,
    }
}

fn edit_job(fleet: &Fleet, edited_item: &Value) -> AgonEdit {
    let schedule = json!({
        "every": "week",
        "on": "Mon",
        "at": { "hour": 9, "minute": 0 },
    });
    AgonEdit {
        command: json!({
            "command": "update_job",
            "task_id": edited_item["id"],
            "task": copy_task(fleet, edited_item),
            "schedule": schedule,
        }),
        changed_field: "/schedule",
        changed_to: schedule,
    }
}

fn save_workflow(fleet: &Fleet, workflow: &Value) -> Value {
    let mut saved = workflow.clone();
    saved["signature"] = Value::Null;
    json!({
        "command": "save_workflow",
        "workspace_id": fleet.workspace_id,
        "workflow": saved,
    })
}

fn edit_workflow(fleet: &Fleet, edited_item: &Value) -> AgonEdit {
    let mut workflow = edited_item.clone();
    let first_step_id = edited_item["agents"][0]["id"].clone();
    if let Some(steps) = workflow["agents"].as_array_mut() {
        steps.push(describe_step(SECOND_STEP_ID, "test", "Run all tests"));
    }
    workflow["connections"] = json!([{
        "from": first_step_id,
        "to": SECOND_STEP_ID,
        "condition": null,
        "round_limit": null,
    }]);
    AgonEdit {
        command: save_workflow(fleet, &workflow),
        changed_field: "/agents/1/name",
        changed_to: json!("test"),
    }
}

fn edit_skill(fleet: &Fleet, edited_item: &Value) -> AgonEdit {
    let instructions =
        extend_text(&edited_item["instructions"], "Sign the app");
    AgonEdit {
        command: json!({
            "command": "update_skill",
            "workspace_id": fleet.workspace_id,
            "skill_id": edited_item["id"],
            "name": edited_item["name"],
            "summary": edited_item["summary"],
            "instructions": instructions,
            "scope": edited_item["scope"],
            "usage": edited_item["usage"],
            "improvement": edited_item["improvement"],
        }),
        changed_field: "/instructions",
        changed_to: instructions,
    }
}

fn edit_rule(fleet: &Fleet, edited_item: &Value) -> AgonEdit {
    AgonEdit {
        command: json!({
            "command": "update_rule",
            "workspace_id": fleet.workspace_id,
            "rule_id": edited_item["id"],
            "title": edited_item["title"],
            "details": edited_item["details"],
            "scope": everywhere(),
        }),
        changed_field: "/scope/projects/kind",
        changed_to: json!("all_projects"),
    }
}

fn edit_project(edited_item: &Value) -> AgonEdit {
    AgonEdit {
        command: json!({
            "command": "create_repository",
            "project_id": edited_item["id"],
            "repository": describe_repository(DOCS_REPOSITORY),
        }),
        changed_field: "/repositories/1/address",
        changed_to: json!(DOCS_REPOSITORY),
    }
}

pub fn plan_asking(
    kind: &str,
    edited_item: &Value,
) -> Result<AgonEdit, String> {
    let command = match kind {
        "project" => json!({
            "command": "update_project",
            "project_id": edited_item["id"],
            "name": edited_item["name"],
            "approval_policy": ASKING_POLICY,
        }),
        "workspace" => json!({
            "command": "change_workspace_approval_policy",
            "workspace_id": edited_item["id"],
            "approval_policy": ASKING_POLICY,
        }),
        _ => return Err(format!("no {kind} asks before a push")),
    };
    Ok(AgonEdit {
        command,
        changed_field: "/approval_policy",
        changed_to: json!(ASKING_POLICY),
    })
}

pub fn plan_pushing(edited_item: &Value) -> AgonEdit {
    let mut repository = edited_item["repositories"][0].clone();
    repository["agent_access"] = json!(PUSHING_ACCESS);
    AgonEdit {
        command: json!({
            "command": "update_repository",
            "project_id": edited_item["id"],
            "repository": repository,
        }),
        changed_field: "/repositories/0/agent_access",
        changed_to: json!(PUSHING_ACCESS),
    }
}

pub fn plan_rename(
    kind: &str,
    edited_item: &Value,
    new_name: &str,
) -> Result<AgonEdit, String> {
    let command = match kind {
        "project" => json!({
            "command": "update_project",
            "project_id": edited_item["id"],
            "name": new_name,
            "approval_policy": edited_item["approval_policy"],
        }),
        "workspace" => json!({
            "command": "rename_workspace",
            "workspace_id": edited_item["id"],
            "name": new_name,
        }),
        _ => return Err(format!("Agon renames no {kind}")),
    };
    Ok(AgonEdit {
        command,
        changed_field: "/name",
        changed_to: json!(new_name),
    })
}

pub fn plan_edit(
    fleet: &Fleet,
    kind: &str,
    edited_item: &Value,
) -> Result<AgonEdit, String> {
    match kind {
        "task" => Ok(edit_task(fleet, edited_item)),
        "job" => Ok(edit_job(fleet, edited_item)),
        "workflow" => Ok(edit_workflow(fleet, edited_item)),
        "skill" => Ok(edit_skill(fleet, edited_item)),
        "rule" => Ok(edit_rule(fleet, edited_item)),
        "project" => Ok(edit_project(edited_item)),
        _ => Err(format!("Agon edits no {kind}")),
    }
}

pub fn plan_task_change(
    fleet: &Fleet,
    title: &str,
    changed_field: &str,
    changed_to: &str,
) -> Result<Value, String> {
    let listing = fleet.run(&list_command(fleet, TASK_KIND))?;
    let saved_task = find_item(TASK_KIND, &listing, title)?;
    let mut task = copy_task(fleet, &saved_task);
    task[changed_field] = json!(changed_to);
    Ok(json!({
        "command": "update_task",
        "task_id": saved_task["id"],
        "task": task,
    }))
}

pub fn plan_runner_change(
    fleet: &Fleet,
    workflow: &Value,
    step_name: &str,
    device_id: &str,
) -> Result<Value, String> {
    let mut changed = workflow.clone();
    let steps = changed["agents"].as_array_mut();
    let step = steps
        .and_then(|steps| {
            steps.iter_mut().find(|step| step["name"] == step_name)
        })
        .ok_or_else(|| format!("the workflow has no agent {step_name}"))?;
    step["runs_on"] =
        json!({ "kind": "specific_runner", "device_id": device_id });
    Ok(save_workflow(fleet, &changed))
}
