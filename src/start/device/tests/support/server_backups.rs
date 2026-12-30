use std::fs;
use std::time::Duration;

use serde_json::{Value, json};

use crate::support::client_pairing::{JoiningClient, pair_joining_client};
use crate::support::error_description::describe;
use crate::support::free_port::pick_free_port;
use crate::support::hosting_steps::read_status;
use crate::support::json_text::read_text;
use crate::support::test_device::TestDevice;
use crate::support::waiting::wait_for;

pub const TAKEOVER_SECONDS: u64 = 3;
const STEADY_TAKEOVER_SECONDS: u64 = 3600;
pub const SYNC_LIMIT: Duration = Duration::from_secs(90);
const STATE_FILE_PATH: &str = "hosted-app-server/state.json";

pub fn start_steady_backup_device() -> Result<TestDevice, String> {
    TestDevice::start_keeping(pick_free_port()?, STEADY_TAKEOVER_SECONDS)
}

pub fn start_server_backup(device: &TestDevice) -> Result<Value, String> {
    device.run(&json!({ "command": "start_server_backup" }))
}

pub fn stop_server_backup(device: &TestDevice) -> Result<Value, String> {
    device.run(&json!({ "command": "stop_server_backup" }))
}

#[must_use]
pub fn build_project_command(workspace_id: &str, name: &str) -> Value {
    json!({
        "command": "create_project",
        "workspace_id": workspace_id,
        "name": name,
        "repositories": [],
    })
}

pub fn create_project(
    device: &TestDevice,
    workspace_id: &str,
    name: &str,
) -> Result<String, String> {
    let created = device.run(&build_project_command(workspace_id, name))?;
    read_text(&created, "/id")
}

pub fn pair_client_at(
    hosting: &TestDevice,
    joining: &TestDevice,
    server_address: &str,
    workspace_id: &str,
    device_name: &str,
) -> Result<(), String> {
    let client = JoiningClient {
        name: device_name,
        server_address,
        workspace_id,
    };
    pair_joining_client(
        &|command| hosting.run(command),
        &|command| joining.run(command),
        &client,
    )
}

pub fn read_app_servers(device: &TestDevice) -> Result<Value, String> {
    let status = read_status(device)?;
    Ok(status["app_servers"].clone())
}

pub fn wait_until_standing(
    device: &TestDevice,
    standing: &str,
    limit: Duration,
) -> Result<Value, String> {
    let description = format!("the device to be the {standing} server");
    wait_for(limit, &description, || {
        let app_servers = read_app_servers(device)?;
        let is_reached = app_servers["this_device"] == standing;
        Ok(is_reached.then_some(app_servers))
    })
}

pub fn read_hosted_state(device: &TestDevice) -> Result<Value, String> {
    let state_path = device.data_directory.path().join(STATE_FILE_PATH);
    let state_bytes = fs::read(state_path).map_err(describe)?;
    serde_json::from_slice(&state_bytes).map_err(describe)
}

pub fn wait_until_copied(
    source: &TestDevice,
    copy: &TestDevice,
) -> Result<Value, String> {
    wait_for(SYNC_LIMIT, "the copy to match its source", || {
        let source_state = read_hosted_state(source)?;
        let Ok(copied_state) = read_hosted_state(copy) else {
            return Ok(None);
        };
        let is_same = source_state["revision"] == copied_state["revision"]
            && source_state["audit_log"] == copied_state["audit_log"];
        Ok(is_same.then_some(copied_state))
    })
}
