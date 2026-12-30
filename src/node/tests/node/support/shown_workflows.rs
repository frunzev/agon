use serde_json::{Value, json};

#[must_use]
pub fn describe_shown_signing(view: &Value) -> Value {
    json!({
        "command": "sign_workflow",
        "workflow_id": view["workflow"]["id"],
        "fingerprint": view["fingerprint"].as_str().unwrap_or_default(),
    })
}

pub fn sign_as_shown(
    mut run: impl FnMut(&Value) -> Result<Value, String>,
    workflow_id: &Value,
) -> Result<Value, String> {
    let workspaces = run(&json!({ "command": "list_workspaces" }))?;
    for listing in workspaces.as_array().into_iter().flatten() {
        let listed = run(&json!({
            "command": "list_workflows",
            "workspace_id": listing["workspace"]["id"],
        }))?;
        let mut views = listed.as_array().into_iter().flatten();
        let shown = views.find(|view| view["workflow"]["id"] == *workflow_id);
        if let Some(view) = shown {
            return run(&describe_shown_signing(view));
        }
    }
    let unlisted = json!({ "workflow": { "id": workflow_id } });
    run(&describe_shown_signing(&unlisted))
}
