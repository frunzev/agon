use serde_json::{Value, json};

#[must_use]
pub fn describe_shown_decision(
    listed: &Value,
    approval_id: &str,
    decision: &str,
) -> Value {
    let views = listed["approvals"].as_array();
    let shown = views
        .into_iter()
        .flatten()
        .find(|view| view["approval"]["id"] == approval_id);
    let fingerprint = shown.and_then(|view| view["fingerprint"].as_str());
    json!({
        "command": "decide_approval",
        "approval_id": approval_id,
        "fingerprint": fingerprint.unwrap_or_default(),
        "decision": decision,
    })
}

pub fn decide_as_shown(
    mut run: impl FnMut(&Value) -> Result<Value, String>,
    approval_id: &str,
    decision: &str,
) -> Result<Value, String> {
    let listed = run(&json!({ "command": "list_approvals" }))?;
    run(&describe_shown_decision(&listed, approval_id, decision))
}
