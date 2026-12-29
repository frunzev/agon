use std::path::Path;

use orchestration_node::commands::dispatch_command;
use orchestration_node::node::Node;
use orchestration_node::node_configuration::{
    DEFAULT_APP_SERVER_PORT, DEFAULT_RUNNER_CLAIM_SECONDS,
    DEFAULT_TAKEOVER_SECONDS, IdentityStoreChoice, LinkNetworkChoice,
    MachineIdentityChoice, NodeConfiguration, OtherDeviceDataChoice,
};
use serde_json::Value;
use tempfile::TempDir;
use tokio::runtime::Runtime;

use super::error_description::describe;
use super::reply_success::read_success;

#[derive(Debug)]
pub struct BareNode {
    runtime: Runtime,
    node: Node,
    _data_directory: TempDir,
}

impl BareNode {
    pub fn open() -> Result<Self, String> {
        let data_directory = TempDir::new().map_err(describe)?;
        let configuration = configure_bare_node(data_directory.path());
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .build()
            .map_err(describe)?;
        let node =
            Node::open_on_hardware(&configuration, None).map_err(describe)?;
        Ok(Self {
            runtime,
            node,
            _data_directory: data_directory,
        })
    }

    pub fn dispatch(&self, command: &Value) -> Result<Value, String> {
        let command_text = command.to_string();
        let dispatching = dispatch_command(&self.node, &command_text);
        let reply_text = self.runtime.block_on(dispatching);
        let reply: Value =
            serde_json::from_str(&reply_text).map_err(describe)?;
        read_success(&reply)
    }
}

pub fn configure_bare_node(data_directory: &Path) -> NodeConfiguration {
    NodeConfiguration {
        data_directory: data_directory.to_path_buf(),
        identity_store: IdentityStoreChoice::File,
        runner: None,
        app_server_port: DEFAULT_APP_SERVER_PORT,
        server_takeover_seconds: DEFAULT_TAKEOVER_SECONDS,
        runner_claim_seconds: DEFAULT_RUNNER_CLAIM_SECONDS,
        machine_identity: MachineIdentityChoice::Named(
            data_directory.display().to_string(),
        ),
        link_network: LinkNetworkChoice::ThisComputer,
        other_device_data: OtherDeviceDataChoice::Refuse,
    }
}
