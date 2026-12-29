use std::path::PathBuf;
use std::sync::Arc;

use orchestration_node::device_files::DeviceFiles;
use orchestration_node::identity_store::{FileIdentityStore, IdentityStore};
use orchestration_node::node::Node;
use orchestration_node::node_configuration::NodeConfiguration;
use orchestration_node::node_runtime::NodeRuntime;
use orchestration_node::runner_bridge::NodeRunnerServer;
use orchestration_p2p::endpoint_secret::EndpointSecret;
use orchestration_security::identity::DeviceIdentity;
use serde_json::{Value, json};
use tempfile::TempDir;

use super::bare_node::configure_bare_node;
pub use super::error_description::describe;
pub use super::json_text::read_text;
pub use super::property_failure::fail;
pub use super::reply_success::read_success;
pub use super::runtime_configuration::THIS_COMPUTER;
use super::runtime_configuration::{RUNNER_OFF, configure_runtime_node};
use super::runtime_replies::send_command;
use super::saved_peer_secret::load_saved_peer_secret;
use super::test_server::TestServer;

pub const UNREACHABLE_SERVER_ADDRESS: &str = "http://127.0.0.1:9";
pub const DEFAULT_DEVICE_ROLE: &str = "client_and_runner";
pub const RUNNER_CLAIM_SECONDS: u64 = 1;
const IDENTITY_FILE_NAME: &str = "device-identity.key";

#[derive(Debug)]
pub struct TestDevice {
    pub runtime: NodeRuntime,
    pub data_directory: TempDir,
    configuration: Value,
}

impl TestDevice {
    pub fn start() -> Result<Self, String> {
        Self::start_with_runner(Some(json!(RUNNER_OFF)))
    }

    pub fn start_runner(runner_settings: &Value) -> Result<Self, String> {
        Self::start_with_runner(Some(runner_settings.clone()))
    }

    pub fn start_detecting_runner() -> Result<Self, String> {
        Self::start_with_runner(None)
    }

    pub fn restart(&mut self) -> Result<(), String> {
        let configuration = self.configuration.to_string();
        let fresh_runtime = NodeConfiguration::from_json(&configuration)
            .and_then(|choices| NodeRuntime::start_on_hardware(&choices, None))
            .map_err(describe)?;
        let stopped_runtime =
            std::mem::replace(&mut self.runtime, fresh_runtime);
        drop(stopped_runtime);
        Ok(())
    }

    pub fn start_hosting_on(app_server_port: u16) -> Result<Self, String> {
        let data_directory = TempDir::new().map_err(describe)?;
        let mut configuration = configure_runtime_node(data_directory.path());
        configuration["app_server_port"] = json!(app_server_port);
        Self::start_with(data_directory, configuration)
    }

    pub fn start_keeping(
        app_server_port: u16,
        takeover_seconds: u64,
    ) -> Result<Self, String> {
        let data_directory = TempDir::new().map_err(describe)?;
        let mut configuration = configure_runtime_node(data_directory.path());
        configuration["app_server_port"] = json!(app_server_port);
        configuration["server_takeover_seconds"] = json!(takeover_seconds);
        Self::start_with(data_directory, configuration)
    }

    pub fn stop(self) -> StoppedDevice {
        let Self {
            runtime,
            data_directory,
            configuration,
        } = self;
        drop(runtime);
        StoppedDevice {
            data_directory,
            configuration,
        }
    }

    pub fn stop_and_start_again(self) -> Result<Self, String> {
        let Self {
            runtime,
            data_directory,
            configuration,
        } = self;
        drop(runtime);
        Self::start_with(data_directory, configuration)
    }

    fn start_with_runner(runner: Option<Value>) -> Result<Self, String> {
        let data_directory = TempDir::new().map_err(describe)?;
        let mut configuration = json!({
            "data_directory": data_directory.path(),
            "machine_identity": { "named": data_directory.path() },
            "identity_store": "file",
            "link_network": THIS_COMPUTER,
            "runner_claim_seconds": RUNNER_CLAIM_SECONDS,
        });
        if let Some(runner) = runner {
            configuration["runner"] = runner;
        }
        Self::start_with(data_directory, configuration)
    }

    fn start_with(
        data_directory: TempDir,
        configuration: Value,
    ) -> Result<Self, String> {
        let runtime = NodeConfiguration::from_json(&configuration.to_string())
            .and_then(|choices| NodeRuntime::start_on_hardware(&choices, None))
            .map_err(describe)?;
        Ok(Self {
            runtime,
            data_directory,
            configuration,
        })
    }

    pub fn open_node(&self) -> Result<Arc<Node>, String> {
        let configuration = configure_bare_node(self.data_directory.path());
        let node =
            Node::open_on_hardware(&configuration, None).map_err(describe)?;
        Ok(Arc::new(node))
    }

    pub fn open_runner_server(&self) -> Result<NodeRunnerServer, String> {
        Ok(NodeRunnerServer::new(self.open_node()?))
    }

    pub fn send(&self, command: &Value) -> Value {
        send_command(&self.runtime, command)
    }

    pub fn run(&self, command: &Value) -> Result<Value, String> {
        read_success(&self.send(command))
    }

    pub fn create_account(
        &self,
        server: &TestServer,
        workspace_name: &str,
    ) -> Result<Value, String> {
        self.create_account_with_role(
            server,
            workspace_name,
            DEFAULT_DEVICE_ROLE,
        )
    }

    pub fn create_account_with_role(
        &self,
        server: &TestServer,
        workspace_name: &str,
        role: &str,
    ) -> Result<Value, String> {
        self.run(&serde_json::json!({
            "command": "create_account",
            "server_address": server.address,
            "setup_code": server.read_setup_code()?,
            "device_name": "air-laptop",
            "role": role,
            "workspace_name": workspace_name,
        }))
    }

    pub fn load_identity(&self) -> Result<Arc<DeviceIdentity>, String> {
        let store = FileIdentityStore::new(self.identity_path());
        let identity = store.load_identity().map_err(describe)?;
        identity
            .map(Arc::new)
            .ok_or_else(|| "the device has no identity".to_owned())
    }

    pub fn load_peer_secret(&self) -> Result<EndpointSecret, String> {
        load_saved_peer_secret(&self.identity_path())
    }

    fn identity_path(&self) -> PathBuf {
        self.data_directory.path().join(IDENTITY_FILE_NAME)
    }
}

#[derive(Debug)]
pub struct StoppedDevice {
    data_directory: TempDir,
    configuration: Value,
}

impl StoppedDevice {
    pub fn open_files(&self) -> Result<DeviceFiles, String> {
        DeviceFiles::open(self.data_directory.path()).map_err(describe)
    }

    pub fn start_again(self) -> Result<TestDevice, String> {
        TestDevice::start_with(self.data_directory, self.configuration)
    }
}

pub fn is_defined_reply(reply: &Value) -> bool {
    let Some(fields) = reply.as_object() else {
        return false;
    };
    let has_success = fields.contains_key("ok");
    let has_error = fields.get("error").is_some_and(Value::is_string);
    let has_kind = fields.get("error_kind").is_some_and(Value::is_string);
    let kind_field_count = usize::from(has_error && has_kind);
    fields.len() == 1 + kind_field_count && (has_success || has_error)
}

pub fn read_device_id(device: &TestDevice) -> Result<String, String> {
    let status = device.run(&json!({ "command": "status" }))?;
    read_text(&status, "/device_id")
}
