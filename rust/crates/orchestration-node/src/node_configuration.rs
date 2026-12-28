use std::path::PathBuf;

use serde::Deserialize;

use crate::node_error::NodeError;
use crate::runner_settings::RunnerChoice;

pub const DEFAULT_APP_SERVER_PORT: u16 = 8731;
pub const DEFAULT_TAKEOVER_SECONDS: u64 = 30;
pub const DEFAULT_RUNNER_CLAIM_SECONDS: u64 = 5;

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum IdentityStoreChoice {
    Keychain,
    File,
    HardwareOrFile,
    EncryptedFile { key: String },
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MachineIdentityChoice {
    #[default]
    ThisMachine,
    Named(String),
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LinkNetworkChoice {
    #[default]
    EveryNetwork,
    ThisComputer,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OtherDeviceDataChoice {
    #[default]
    Refuse,
    SetAside,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NodeConfiguration {
    pub data_directory: PathBuf,
    pub identity_store: IdentityStoreChoice,
    pub runner: Option<RunnerChoice>,
    #[serde(default = "choose_default_app_server_port")]
    pub app_server_port: u16,
    #[serde(default = "choose_default_takeover_seconds")]
    pub server_takeover_seconds: u64,
    #[serde(default = "choose_default_runner_claim_seconds")]
    pub runner_claim_seconds: u64,
    #[serde(default)]
    pub machine_identity: MachineIdentityChoice,
    #[serde(default)]
    pub link_network: LinkNetworkChoice,
    #[serde(default)]
    pub other_device_data: OtherDeviceDataChoice,
}

fn choose_default_app_server_port() -> u16 {
    DEFAULT_APP_SERVER_PORT
}

fn choose_default_takeover_seconds() -> u64 {
    DEFAULT_TAKEOVER_SECONDS
}

fn choose_default_runner_claim_seconds() -> u64 {
    DEFAULT_RUNNER_CLAIM_SECONDS
}

impl NodeConfiguration {
    pub fn from_json(configuration_json: &str) -> Result<Self, NodeError> {
        serde_json::from_str(configuration_json).map_err(|error| {
            NodeError::Startup(format!("invalid configuration: {error}"))
        })
    }
}
