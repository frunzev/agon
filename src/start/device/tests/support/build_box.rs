use std::path::Path;

use serde_json::{Value, json};

use crate::support::error_description::describe;
use crate::support::node_process::{
    EnvironmentVariable, NodeProcess, ProcessSetup,
};
use crate::support::test_device::RUNNER_CLAIM_SECONDS;
use crate::support::test_server::TestServer;

const SEARCH_PATH_VARIABLE: &str = "PATH";

#[derive(Debug)]
pub struct BuildBox {
    pub server: TestServer,
    pub runner: NodeProcess,
    pub environment: Vec<EnvironmentVariable>,
}

pub fn configure_build_box(data_directory: &Path) -> Value {
    json!({
        "data_directory": data_directory,
        "machine_identity": { "named": data_directory },
        "identity_store": "hardware_or_file",
        "link_network": "this_computer",
        "runner_claim_seconds": RUNNER_CLAIM_SECONDS,
    })
}

pub fn build_search_path_from(first_folder: &Path) -> Result<String, String> {
    let inherited_path =
        std::env::var(SEARCH_PATH_VARIABLE).map_err(describe)?;
    Ok(format!("{}:{inherited_path}", first_folder.display()))
}

pub fn start_build_box(
    configuration: &Value,
    search_path: String,
) -> Result<BuildBox, String> {
    let server = TestServer::start()?;
    let environment = vec![(SEARCH_PATH_VARIABLE, search_path)];
    let runner = NodeProcess::start(&ProcessSetup {
        configuration,
        environment: &environment,
    })?;
    runner.run(&json!({
        "command": "create_account",
        "server_address": server.address,
        "setup_code": server.read_setup_code()?,
        "device_name": "build-box",
        "role": "client_and_runner",
        "workspace_name": "acme",
    }))?;
    Ok(BuildBox {
        server,
        runner,
        environment,
    })
}
