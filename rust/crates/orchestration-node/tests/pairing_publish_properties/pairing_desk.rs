use std::future::pending;
use std::sync::Arc;

use orchestration_node::node_configuration::NodeConfiguration;
use orchestration_node::node_configuration::PeerRelayChoice;
use orchestration_node::node_runtime::NodeRuntime;
use orchestration_server::{SystemClock, serve_app_server};
use proptest::prop_oneof;
use proptest::strategy::{Just, Strategy};
use serde_json::{Value, json};
use tempfile::TempDir;
use tokio::runtime::Runtime;

use crate::bare_node::BareNode;
use crate::error_description::describe;
use crate::local_app_server::{
    build_create_account_command_for, open_on_loopback,
};
pub use crate::property_failure::fail;
use crate::runtime_commands::run_on_runtime;
use crate::runtime_configuration::configure_runtime_node;

pub const PUBLISH_CASES: u32 = 4;
pub const RENDEZVOUS_PROBLEM_FIELD: &str = "rendezvous_problem";
pub const NO_PEER_ENDPOINT: &str = "this node has no peer endpoint";
const MAXIMUM_ACTIONS: usize = 5;
const RELAY_DISABLED: &str = "disabled";

#[derive(Clone, Copy, Debug)]
pub enum PairingAction {
    Start,
    CancelLatest,
}

pub trait PairingDevice {
    fn run(&self, command: &Value) -> Result<Value, String>;
}

#[derive(Debug)]
pub struct LocalAppServer {
    _serving_runtime: Runtime,
    address: String,
    data_directory: TempDir,
}

#[derive(Debug)]
pub struct BareDevice {
    node: BareNode,
}

#[derive(Debug)]
pub struct RuntimeDevice {
    runtime: NodeRuntime,
    _data_directory: TempDir,
}

pub fn pairing_actions() -> impl Strategy<Value = Vec<PairingAction>> {
    let action = prop_oneof![
        Just(PairingAction::Start),
        Just(PairingAction::CancelLatest),
    ];
    proptest::collection::vec(action, 1..=MAXIMUM_ACTIONS)
}

pub fn peer_relay_choices() -> impl Strategy<Value = PeerRelayChoice> {
    prop_oneof![
        Just(PeerRelayChoice::Disabled),
        Just(PeerRelayChoice::Default),
    ]
}

impl LocalAppServer {
    pub fn start() -> Result<Self, String> {
        let opened = open_on_loopback(Arc::new(SystemClock))?;
        let shared_server = Arc::new(opened.server);
        opened.runtime.spawn(serve_app_server(
            opened.listener,
            shared_server,
            pending(),
        ));
        Ok(Self {
            _serving_runtime: opened.runtime,
            address: opened.address,
            data_directory: opened.data_directory,
        })
    }

    fn build_create_account_command(&self) -> Result<Value, String> {
        let data_directory = self.data_directory.path();
        build_create_account_command_for(&self.address, data_directory)
    }
}

impl BareDevice {
    pub fn open_with_account(
        server: &LocalAppServer,
        peer_relay: PeerRelayChoice,
    ) -> Result<Self, String> {
        let device = Self {
            node: BareNode::open(peer_relay)?,
        };
        device.run(&server.build_create_account_command()?)?;
        Ok(device)
    }
}

impl PairingDevice for BareDevice {
    fn run(&self, command: &Value) -> Result<Value, String> {
        self.node.dispatch(command)
    }
}

impl RuntimeDevice {
    pub fn start_local_only_with_account(
        server: &LocalAppServer,
    ) -> Result<Self, String> {
        let data_directory = TempDir::new().map_err(describe)?;
        let configuration =
            configure_runtime_node(data_directory.path(), RELAY_DISABLED);
        let runtime = NodeConfiguration::from_json(&configuration.to_string())
            .and_then(|choices| NodeRuntime::start_on_hardware(&choices, None))
            .map_err(describe)?;
        let device = Self {
            runtime,
            _data_directory: data_directory,
        };
        device.run(&server.build_create_account_command()?)?;
        Ok(device)
    }
}

impl PairingDevice for RuntimeDevice {
    fn run(&self, command: &Value) -> Result<Value, String> {
        run_on_runtime(&self.runtime, command)
    }
}

pub fn start_pairing(device: &dyn PairingDevice) -> Result<Value, String> {
    device.run(&json!({ "command": "start_pairing" }))
}

pub fn cancel_pairing(
    device: &dyn PairingDevice,
    session: &Value,
) -> Result<Value, String> {
    device.run(&json!({
        "command": "cancel_pairing",
        "code": session["code"],
    }))
}

pub fn read_status_problem(
    device: &dyn PairingDevice,
) -> Result<Value, String> {
    let status = device.run(&json!({ "command": "status" }))?;
    read_reply_problem(&status)
}

pub fn read_reply_problem(reply: &Value) -> Result<Value, String> {
    let problem = reply.get(RENDEZVOUS_PROBLEM_FIELD).cloned();
    problem.ok_or_else(|| format!("{RENDEZVOUS_PROBLEM_FIELD} is missing"))
}
