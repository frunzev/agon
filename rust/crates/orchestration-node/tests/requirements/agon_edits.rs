use serde_json::{Value, json};

use crate::agon_items::{describe_repository, describe_step, everywhere};
use crate::fleet::Fleet;

const SECOND_STEP_ID: &str = "00000000-0000-0000-0000-000000000002";
const DOCS_REPOSITORY: &str = "github.com/acme/docs";
const ASKING_POLICY: &str = "ask_before_risky_actions";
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

pub fn copy_task(fleet: &Fleet, item: &Value) -> Value {
    let mut task = json!({
        "workspace_id": fleet.workspace_id,
        "project_id": fleet.project_id,
    });
    for field in JOB_FIELDS_WITHOUT_PLACE {
        task[field] = item[field].clone();
    }
    task
}

fn extend_text(text: &Value, addition: &str) -> Value {
    json!(format!("{}. {addition}", text.as_str().unwrap_or_default()))
}

fn edit_task(fleet: &Fleet, item: &Value) -> AgonEdit {
    let details = extend_text(&item["details"], "Also cover logout");
    let mut task = copy_task(fleet, item);
    task["details"] = details.clone();
    AgonEdit {
        command: json!({
            "command": "update_task",
            "task_id": item["id"],
            "task": task,
        }),
        changed_field: "/details",
        changed_to: details,
    }
}

fn edit_job(fleet: &Fleet, item: &Value) -> AgonEdit {
    let schedule = json!({
        "every": "week",
        "on": "Mon",
        "at": { "hour": 9, "minute": 0 },
    });
    AgonEdit {
        command: json!({
            "command": "update_job",
            "task_id": item["id"],
            "task": copy_task(fleet, item),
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

fn edit_workflow(fleet: &Fleet, item: &Value) -> AgonEdit {
    let mut workflow = item.clone();
    let first_step_id = item["agents"][0]["id"].clone();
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

fn edit_skill(fleet: &Fleet, item: &Value) -> AgonEdit {
    let instructions = extend_text(&item["instructions"], "Sign the app");
    AgonEdit {
        command: json!({
            "command": "update_skill",
            "workspace_id": fleet.workspace_id,
            "skill_id": item["id"],
            "name": item["name"],
            "summary": item["summary"],
            "instructions": instructions,
            "scope": item["scope"],
            "usage": item["usage"],
            "improvement": item["improvement"],
        }),
        changed_field: "/instructions",
        changed_to: instructions,
    }
}

fn edit_rule(fleet: &Fleet, item: &Value) -> AgonEdit {
    AgonEdit {
        command: json!({
            "command": "update_rule",
            "workspace_id": fleet.workspace_id,
            "rule_id": item["id"],
            "title": item["title"],
            "details": item["details"],
            "scope": everywhere(),
        }),
        changed_field: "/scope/projects/kind",
        changed_to: json!("all_projects"),
    }
}

fn edit_project(item: &Value) -> AgonEdit {
    AgonEdit {
        command: json!({
            "command": "create_repository",
            "project_id": item["id"],
            "repository": describe_repository(DOCS_REPOSITORY),
        }),
        changed_field: "/repositories/1/address",
        changed_to: json!(DOCS_REPOSITORY),
    }
}

fn edit_workspace(item: &Value) -> AgonEdit {
    AgonEdit {
        command: json!({
            "command": "change_workspace_approval_policy",
            "workspace_id": item["id"],
            "approval_policy": ASKING_POLICY,
        }),
        changed_field: "/approval_policy",
        changed_to: json!(ASKING_POLICY),
    }
}

pub fn plan_edit(
    fleet: &Fleet,
    kind: &str,
    item: &Value,
) -> Result<AgonEdit, String> {
    match kind {
        "task" => Ok(edit_task(fleet, item)),
        "job" => Ok(edit_job(fleet, item)),
        "workflow" => Ok(edit_workflow(fleet, item)),
        "skill" => Ok(edit_skill(fleet, item)),
        "rule" => Ok(edit_rule(fleet, item)),
        "project" => Ok(edit_project(item)),
        "workspace" => Ok(edit_workspace(item)),
        _ => Err(format!("Agon edits no {kind}")),
    }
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
