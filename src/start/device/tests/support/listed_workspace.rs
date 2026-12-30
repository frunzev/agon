use serde_json::{Value, json};

use crate::support::test_device::TestDevice;

pub fn read_listed_workspace(
    device: &TestDevice,
    workspace_id: &str,
) -> Result<Value, String> {
    let views = device.run(&json!({ "command": "list_workspaces" }))?;
    for view in views.as_array().cloned().unwrap_or_default() {
        if view["workspace"]["id"] == json!(workspace_id) {
            return Ok(view["workspace"].clone());
        }
    }
    Err(format!("workspace {workspace_id} is not listed"))
}
