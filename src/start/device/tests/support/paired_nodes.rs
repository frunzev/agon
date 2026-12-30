use agon_modules::devices::PeerAddress;
use serde_json::{Value, json};
use tempfile::TempDir;

use crate::support::error_description::describe;
use crate::support::hardware_node::HardwareNode;
use crate::support::join_finishing::finish_join;
use crate::support::json_text::read_text;
use crate::support::test_server::TestServer;

const RUNNER_FIELD: &str = "runner";

#[derive(Debug)]
pub struct PairedNodes {
    pub server: TestServer,
    pub client: HardwareNode,
    pub client_data: TempDir,
    pub runner: HardwareNode,
    pub runner_data: TempDir,
    pub runner_id: String,
}

impl PairedNodes {
    pub fn start(runner_choice: Value) -> Result<Self, String> {
        let server = TestServer::start()?;
        let client_data = TempDir::new().map_err(describe)?;
        let client = HardwareNode::start(client_data.path(), None, &[])?;
        let account = client.create_account(&server)?;

        let runner_data = TempDir::new().map_err(describe)?;
        let changed_fields = [(RUNNER_FIELD, runner_choice)];
        let runner =
            HardwareNode::start(runner_data.path(), None, &changed_fields)?;
        let session = client.run(&json!({ "command": "start_pairing" }))?;
        runner.run(&json!({
            "command": "join_with_code",
            "server_address": server.address,
            "code": read_text(&session, "/display_code")?,
            "device_name": "scripted-runner",
            "role": "runner",
        }))?;
        client.run(&json!({
            "command": "approve_pairing",
            "code": session["code"],
            "workspace_ids": [account["workspaces"][0]["id"]],
        }))?;
        let joined = finish_join(&|command| runner.run(command))?;

        Ok(Self {
            server,
            client,
            client_data,
            runner,
            runner_data,
            runner_id: read_text(&joined, "/device/id")?,
        })
    }
}

pub fn read_announced_address(
    node: &HardwareNode,
) -> Result<Option<PeerAddress>, String> {
    let status = node.run(&json!({ "command": "status" }))?;
    let announced = status["peer"]["published_address"].clone();
    serde_json::from_value(announced).map_err(describe)
}
