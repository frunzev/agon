use std::path::Path;
use std::sync::Arc;

use orchestration_node::identity_store::SecureHardware;
use orchestration_node::node_configuration::NodeConfiguration;
use orchestration_node::node_runtime::NodeRuntime;
use serde_json::{Value, json};

use super::error_description::describe;
use super::runtime_commands::run_on_runtime;
use super::runtime_configuration::configure_runtime_node;
use super::test_device::RELAY_DISABLED;
use super::test_server::TestServer;

pub type NodeHardware = Option<Arc<dyn SecureHardware>>;

#[derive(Debug)]
pub struct HardwareNode {
    runtime: NodeRuntime,
}

impl HardwareNode {
    pub fn start(
        data_directory: &Path,
        hardware: NodeHardware,
        changed_fields: &[(&str, Value)],
    ) -> Result<Self, String> {
        let mut fields =
            configure_runtime_node(data_directory, RELAY_DISABLED);
        for (name, value) in changed_fields {
            fields[*name] = value.clone();
        }
        let configuration = NodeConfiguration::from_json(&fields.to_string())
            .map_err(describe)?;
        let runtime = NodeRuntime::start_on_hardware(&configuration, hardware)
            .map_err(describe)?;
        Ok(Self { runtime })
    }

    pub fn run(&self, command: &Value) -> Result<Value, String> {
        run_on_runtime(&self.runtime, command)
    }

    pub fn create_account(
        &self,
        server: &TestServer,
    ) -> Result<Value, String> {
        self.run(&json!({
            "command": "create_account",
            "server_address": server.address,
            "setup_code": server.read_setup_code()?,
            "device_name": "air-laptop",
            "role": "client",
            "workspace_name": "acme",
        }))
    }

    pub fn read_only_device(&self) -> Result<Value, String> {
        let listed = self.run(&json!({ "command": "list_devices" }))?;
        let device = listed.pointer("/0/device").cloned();
        device.ok_or_else(|| "no device is listed".to_owned())
    }
}
