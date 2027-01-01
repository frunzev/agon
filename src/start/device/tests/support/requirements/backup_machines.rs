use std::fs;
use std::net::{Ipv4Addr, UdpSocket};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use agon_modules::devices::{
    EndpointSecret, Node, NodeConfiguration, PeerDialer, ServerAddress,
    ServerClient, TrustedDevices,
};
use agon_modules::tasks::AttachedFileStorage;
use agon_modules::workspaces::WorkspaceKeyring;
use agon_shared::encryption::DeviceIdentity;
use agon_shared::ids::{AttachedFileId, WorkspaceId};
use agon_start_device::node_runtime::NodeRuntime;
use serde_json::{Value, json};
use tempfile::TempDir;
use tokio::runtime::Runtime;

use crate::support::client_pairing::{JoiningClient, pair_joining_client};
use crate::support::error_description::describe;
use crate::support::free_port::pick_free_port;
use crate::support::json_text::read_text;
use crate::support::kept_keys::copy_kept_keys;
use crate::support::reply_success::read_success;
use crate::support::requirements::machine_identities::read_device_identity;
use crate::support::saved_peer_secret::load_saved_peer_secret;
use crate::support::waiting::wait_for;

pub const TAKEOVER_SECONDS: u64 = 3;
const SERVER_KEY_FILE_NAME: &str = "server-identity.key";
const SERVER_FOLDER_NAME: &str = "hosted-app-server";
const TRUSTED_DEVICES_FILE_NAME: &str = "trusted-devices.json";
const STATE_FILE_NAME: &str = "state.json";
const KEPT_ASIDE_FOLDER_NAME: &str = "kept-aside";
const UNSAVED_STATE_FILE_NAME: &str = "state.tmp";
const LATEST_COPY_REQUEST: &str = "/app_servers/servers/1/copy/verified_at";
const CLIENT_ROLE: &str = "client";
const IDENTITY_FILE_NAME: &str = "device-identity.key";
const LEAVING_LIMIT: Duration = Duration::from_secs(10);

#[derive(Debug)]
pub struct BackupMachine {
    runtime: Option<NodeRuntime>,
    data_folder: TempDir,
    port: u16,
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

    fn configure(&self) -> Result<NodeConfiguration, String> {
        let configuration = json!({
            "data_directory": self.data_folder.path(),
            "machine_identity": { "named": self.data_folder.path() },
            "identity_store": "file",
            "link_network": "this_computer",
            "runner": "off",
            "app_server_port": self.port,
            "server_takeover_seconds": TAKEOVER_SECONDS,
        });
        NodeConfiguration::from_json(&configuration.to_string())
            .map_err(describe)
    }

    pub fn start_again(&mut self) -> Result<(), String> {
        let runtime = NodeRuntime::start_on_hardware(&self.configure()?, None)
            .map_err(describe)?;
        self.runtime = Some(runtime);
        Ok(())
    }

    pub fn start_elsewhere(&mut self) -> Result<(), String> {
        let former_address =
            ServerAddress::parse(&self.read_hosted_address()?)
                .map_err(describe)?;
        self.stop();
        let former_places = former_address.direct_addresses();
        let _taken_place =
            wait_for(LEAVING_LIMIT, "the former address to be free", || {
                Ok(UdpSocket::bind(former_places).ok())
            })?;
        self.start_again()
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

    pub fn read_hosted_address(&self) -> Result<String, String> {
        read_text(&self.read_status()?, "/hosted_server_address")
    }

    pub fn ask_to_join(
        &self,
        machine_name: &str,
        shown_pairing: &Value,
    ) -> Result<(), String> {
        self.run(&json!({
            "command": "join_with_code",
            "server_address": shown_pairing["server_address"],
            "code": shown_pairing["display_code"],
            "device_name": machine_name,
            "role": CLIENT_ROLE,
        }))?;
        Ok(())
    }

    pub fn read_device_id(&self) -> Result<String, String> {
        read_text(&self.read_status()?, "/device_id")
    }

    pub fn read_standing(&self) -> Result<String, String> {
        read_text(&self.read_status()?, "/app_servers/this_device")
    }

    pub fn read_latest_copy_request(&self) -> Result<String, String> {
        read_text(&self.read_status()?, LATEST_COPY_REQUEST)
    }

    pub fn read_identity(&self) -> Result<DeviceIdentity, String> {
        read_device_identity(self.data_folder.path())
    }

    pub fn read_server_identity(&self) -> Result<DeviceIdentity, String> {
        let path = self.server_folder().join(SERVER_KEY_FILE_NAME);
        let secret = fs::read(path).map_err(describe)?;
        DeviceIdentity::from_secret_bytes(&secret).map_err(describe)
    }

    pub fn trusted_devices(&self) -> TrustedDevices {
        let folder = self.data_folder.path();
        TrustedDevices::kept_in(folder.join(TRUSTED_DEVICES_FILE_NAME))
    }

    pub fn copy_keys(&self) -> Result<WorkspaceKeyring, String> {
        copy_kept_keys(self.data_folder.path())
    }

    pub fn read_peer_secret(&self) -> Result<EndpointSecret, String> {
        let identity_path = self.data_folder.path().join(IDENTITY_FILE_NAME);
        load_saved_peer_secret(&identity_path)
    }

    pub fn local_address(&self) -> String {
        format!("http://{}:{}", Ipv4Addr::LOCALHOST, self.port)
    }

    fn state_path(&self) -> PathBuf {
        self.server_folder().join(STATE_FILE_NAME)
    }

    fn server_folder(&self) -> PathBuf {
        self.data_folder.path().join(SERVER_FOLDER_NAME)
    }

    pub fn stored_files(&self) -> AttachedFileStorage {
        AttachedFileStorage::new(&self.server_folder())
    }

    pub fn open_attached_file(
        &self,
        workspace_id: WorkspaceId,
        file_id: AttachedFileId,
    ) -> Result<Vec<u8>, String> {
        let node = Node::open_on_hardware(&self.configure()?, None)
            .map_err(describe)?;
        let session = node.open_session().map_err(describe)?;
        let address = ServerAddress::Web(self.local_address());
        let dialer = Arc::new(PeerDialer::default());
        let server =
            ServerClient::connect(&address, &dialer).map_err(describe)?;
        let client = server.signed(&session.identity);

        let sealed_contents = Runtime::new()
            .map_err(describe)?
            .block_on(client.read_attached_file(workspace_id, file_id))
            .map_err(describe)?;
        let workspace_key =
            session.keyring.key_for(workspace_id).map_err(describe)?;
        workspace_key.decrypt(&sealed_contents).map_err(describe)
    }

    pub fn kept_aside_folder(&self) -> PathBuf {
        self.server_folder().join(KEPT_ASIDE_FOLDER_NAME)
    }

    pub fn holds_server_data(&self) -> bool {
        self.state_path().exists()
    }

    pub fn read_server_data(&self) -> Result<Value, String> {
        let state_bytes = fs::read(self.state_path()).map_err(describe)?;
        serde_json::from_slice(&state_bytes).map_err(describe)
    }

    pub fn prevent_saving_copies(&self) -> Result<(), String> {
        let blocked_path = self.server_folder().join(UNSAVED_STATE_FILE_NAME);
        fs::create_dir(blocked_path).map_err(describe)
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
    let client = JoiningClient {
        name: joining_name,
        server_address: &host.read_hosted_address()?,
        workspace_id,
    };
    pair_joining_client(
        &|command| host.run(command),
        &|command| joining.run(command),
        &client,
    )
}
