use std::path::{Path, PathBuf};

use agon_modules::devices::NodeConfiguration;
use agon_start_device::node_runtime::NodeRuntime;
use serde_json::{Value, json};

use crate::support::error_description::describe;
use crate::support::hosting_steps::{
    HOSTED_WORKSPACE_NAME, HOSTING_DEVICE_NAME,
};
use crate::support::json_text::read_text;
use crate::support::runtime_commands::run_on_runtime;
use crate::support::runtime_configuration::THIS_COMPUTER;

const RUNNER_OFF: &str = "off";
const HOSTING_ROLE: &str = "client";
const HOSTED_SERVER_DIRECTORY_NAME: &str = "hosted-app-server";
const HOSTED_SERVER_RECORD_NAME: &str = "hosted-app-server.json";

pub fn start_runtime(
    data_directory: &Path,
    app_server_port: u16,
) -> Result<NodeRuntime, String> {
    let configuration = json!({
        "data_directory": data_directory,
        "machine_identity": { "named": data_directory },
        "identity_store": "file",
        "link_network": THIS_COMPUTER,
        "runner": RUNNER_OFF,
        "app_server_port": app_server_port,
    });
    NodeConfiguration::from_json(&configuration.to_string())
        .and_then(|choices| NodeRuntime::start_on_hardware(&choices, None))
        .map_err(describe)
}

pub fn host_on(runtime: &NodeRuntime) -> Result<Value, String> {
    run_on_runtime(
        runtime,
        &json!({
            "command": "create_hosted_account",
            "workspace_name": HOSTED_WORKSPACE_NAME,
            "device_name": HOSTING_DEVICE_NAME,
            "role": HOSTING_ROLE,
        }),
    )
}

pub fn read_hosted_address_on(
    runtime: &NodeRuntime,
) -> Result<String, String> {
    let status = run_on_runtime(runtime, &json!({ "command": "status" }))?;
    read_text(&status, "/hosted_server_address")
}

pub fn hosted_directory_in(data_directory: &Path) -> PathBuf {
    data_directory.join(HOSTED_SERVER_DIRECTORY_NAME)
}

pub fn hosted_record_in(data_directory: &Path) -> PathBuf {
    data_directory.join(HOSTED_SERVER_RECORD_NAME)
}
