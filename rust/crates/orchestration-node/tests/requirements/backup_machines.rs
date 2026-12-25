use std::fs;
use std::net::{Ipv4Addr, TcpListener};
use std::path::PathBuf;

use orchestration_node::node_configuration::NodeConfiguration;
use orchestration_node::node_runtime::NodeRuntime;
use orchestration_security::identity::DeviceIdentity;
use serde_json::{Value, json};
use tempfile::TempDir;

use crate::client_pairing::{JoiningClient, pair_joining_client};
use crate::fleet_text::{describe, read_success, read_text};
use crate::machine_identities::read_device_identity;

pub const TAKEOVER_SECONDS: u64 = 3;
const ANY_FREE_PORT: u16 = 0;
const STATE_FILE_PATH: &str = "hosted-app-server/state.json";
const CLIENT_ROLE: &str = "client";

#[derive(Debug)]
pub struct BackupMachine {
    runtime: Option<NodeRuntime>,
    data_folder: TempDir,
    port: u16,
}

fn pick_free_port() -> Result<u16, String> {
    let listener = TcpListener::bind((Ipv4Addr::UNSPECIFIED, ANY_FREE_PORT))
        .map_err(describe)?;
    let address = listener.local_addr().map_err(describe)?;
    Ok(address.port())
}

impl BackupMachine {
    pub fn start() -> Result<Self, String> {
        let mut machine = Self {
            runtime: None,
            data_folder: TempDir::new().map_err(describe)?,
            port: pick_free_port()?,
        };
        machine.start_again()?;
        Ok(machine)
    }

    pub fn start_again(&mut self) -> Result<(), String> {
        let configuration = json!({
            "data_directory": self.data_folder.path(),
            "machine_identity": { "named": self.data_folder.path() },
            "identity_store": "file",
            "peer_relay": "disabled",
            "runner": "off",
            "app_server_port": self.port,
            "server_takeover_seconds": TAKEOVER_SECONDS,
        });
        let runtime = NodeConfiguration::from_json(&configuration.to_string())
            .and_then(|choices| NodeRuntime::start_on_hardware(&choices, None))
            .map_err(describe)?;
        self.runtime = Some(runtime);
        Ok(())
    }

    pub fn stop(&mut self) {
        self.runtime = None;
    }

    pub fn run(&self, command: &Value) -> Result<Value, String> {
        let runtime = self.runtime.as_ref().ok_or("the machine is stopped")?;
        let reply_text = runtime.handle_command(&command.to_string());
        let reply: Value =
            serde_json::from_str(&reply_text).map_err(describe)?;
        read_success(&reply)
    }

    pub fn host_app_server(
        &self,
        machine_name: &str,
        workspace_name: &str,
    ) -> Result<Value, String> {
        self.run(&json!({
            "command": "create_hosted_account",
            "workspace_name": workspace_name,
            "device_name": machine_name,
            "role": CLIENT_ROLE,
        }))
    }

    pub fn read_status(&self) -> Result<Value, String> {
        self.run(&json!({ "command": "status" }))
    }

    pub fn read_device_id(&self) -> Result<String, String> {
        read_text(&self.read_status()?, "/device_id")
    }

    pub fn read_standing(&self) -> Result<String, String> {
        read_text(&self.read_status()?, "/app_servers/this_device")
    }

    pub fn read_identity(&self) -> Result<DeviceIdentity, String> {
        read_device_identity(self.data_folder.path())
    }

    pub fn local_address(&self) -> String {
        format!("http://{}:{}", Ipv4Addr::LOCALHOST, self.port)
    }

    fn state_path(&self) -> PathBuf {
        self.data_folder.path().join(STATE_FILE_PATH)
    }

    pub fn holds_server_data(&self) -> bool {
        self.state_path().exists()
    }

    pub fn read_server_data(&self) -> Result<Value, String> {
        let state_bytes = fs::read(self.state_path()).map_err(describe)?;
        serde_json::from_slice(&state_bytes).map_err(describe)
    }

    pub fn write_server_data(&self, state: &Value) -> Result<(), String> {
        fs::write(self.state_path(), state.to_string()).map_err(describe)
    }
}

pub fn pair_client(
    host: &BackupMachine,
    joining: &BackupMachine,
    joining_name: &str,
    workspace_id: &str,
) -> Result<(), String> {
    let server_address =
        read_text(&host.read_status()?, "/hosted_server_address")?;
    let client = JoiningClient {
        name: joining_name,
        server_address: &server_address,
        workspace_id,
    };
    pair_joining_client(
        &|command| host.run(command),
        &|command| joining.run(command),
        &client,
    )
}
