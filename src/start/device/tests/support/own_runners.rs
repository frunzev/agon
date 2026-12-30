use serde_json::{Value, json};

use crate::support::json_text::read_text;

const OWN_WORKSPACE_ID: &str = "/account/workspaces/0/id";

pub fn list_own_runners<Run>(run_command: Run) -> Result<Value, String>
where
    Run: Fn(&Value) -> Result<Value, String>,
{
    let status = run_command(&json!({ "command": "status" }))?;
    run_command(&json!({
        "command": "list_runners",
        "workspace_id": read_text(&status, OWN_WORKSPACE_ID)?,
    }))
}
