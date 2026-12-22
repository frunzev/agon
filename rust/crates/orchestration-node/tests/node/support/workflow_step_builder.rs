use serde_json::{Value, json};

const ORIGIN_COORDINATE: f64 = 0.0;

pub fn canvas_position(horizontal: f64, vertical: f64) -> Value {
    json!({ "horizontal": horizontal, "vertical": vertical })
}

pub fn build_agent_step(
    agent_id: &str,
    name: &str,
    task: &str,
    position: &Value,
) -> Value {
    json!({
        "id": agent_id,
        "name": name,
        "kind": "claude_code",
        "task": task,
        "runs_on": { "kind": "any_free_runner" },
        "skills": [],
        "uses_automatic_skills": false,
        "approval_policy": "never_ask",
        "position": position,
    })
}

pub fn build_workflow_step(
    agent_id: &str,
    name: &str,
    step_kind: &str,
    task: &str,
) -> Value {
    let origin = canvas_position(ORIGIN_COORDINATE, ORIGIN_COORDINATE);
    let mut step = build_agent_step(agent_id, name, task, &origin);
    step["step_kind"] = json!(step_kind);
    step
}
