mod former_servers;
mod highest_term;
mod newest_work;
mod runner_directories;

use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use agon_shared::files::{
    new_file_options, remove_file_if_present, replace_file_atomically,
};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::node_error::NodeError;
use crate::agents::{AgentPlace, ChosenOffers, StoredOffers};
use crate::devices::shared::{
    AccountView, DeviceRegistration, DeviceRole, PairingPublicKeys,
    ServerGroup,
};

pub use former_servers::FORMER_SERVERS_FILE_NAME;
pub use highest_term::HIGHEST_TERM_FILE_NAME;
use newest_work::NEWEST_WORK_FILE_NAME;
pub use newest_work::SignedWork;

pub(crate) const ACCOUNT_FILE_NAME: &str = "account.json";
const PENDING_JOIN_FILE_NAME: &str = "pending-join.json";
const IDENTITY_FILE_NAME: &str = "device-identity.key";
pub(crate) const HARDWARE_KEY_FILE_NAME: &str = "hardware-key.handle";
pub(crate) const SEALED_IDENTITY_FILE_NAME: &str = "device-identity.sealed";
const SERVER_FILE_NAME: &str = "app-server.json";
const HOSTED_SERVER_FILE_NAME: &str = "hosted-app-server.json";
const HOSTED_SERVER_DIRECTORY_NAME: &str = "hosted-app-server";
const SERVER_GROUP_FILE_NAME: &str = "server-group.json";
const AGENT_PLACE_FILE_NAME: &str = "agent-place.json";
const NETWORK_REACH_FILE_NAME: &str = "network-reach.json";
const LINK_PORT_FILE_NAME: &str = "link-port.json";

const TRUSTED_DEVICES_FILE_NAME: &str = "trusted-devices.json";
const ACCOUNT_RECORD_NAME: &str = "account";
const PENDING_JOIN_RECORD_NAME: &str = "pending join";
const SERVER_RECORD_NAME: &str = "server address";
const HOSTED_SERVER_RECORD_NAME: &str = "hosted server";
const SERVER_GROUP_RECORD_NAME: &str = "server group";
const AGENT_PLACE_RECORD_NAME: &str = "agent places";
pub const REPOSITORY_CACHE_DIRECTORY_NAME: &str = "repository-cache";
pub const WORKTREES_DIRECTORY_NAME: &str = "worktrees";
const DEVICE_RECORD_FILE_NAMES: [&str; 8] = [
    FORMER_SERVERS_FILE_NAME,
    SERVER_GROUP_FILE_NAME,
    ACCOUNT_FILE_NAME,
    TRUSTED_DEVICES_FILE_NAME,
    PENDING_JOIN_FILE_NAME,
    SERVER_FILE_NAME,
    HIGHEST_TERM_FILE_NAME,
    NEWEST_WORK_FILE_NAME,
];

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PendingJoin {
    pub join_id: Uuid,
    pub display_code: String,
    #[serde(default)]
    pub joiner_nonce: Vec<u8>,
    #[serde(default)]
    pub approver: PairingPublicKeys,
    #[serde(default)]
    pub approver_commitment: Vec<u8>,
    #[serde(default)]
    pub confirmed_words: Vec<String>,
    #[serde(default)]
    pub asked_device: Option<DeviceRegistration>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct PendingJoinView {
    pub join_id: Uuid,
    pub display_code: String,
    pub role: Option<DeviceRole>,
}

impl PendingJoin {
    #[must_use]
    pub fn view(&self) -> PendingJoinView {
        PendingJoinView {
            join_id: self.join_id,
            display_code: self.display_code.clone(),
            role: self.asked_device.as_ref().map(|asked| asked.role),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AppServerRecord {
    pub server_address: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct HostedServerRecord {
    pub port: u16,
}

#[derive(Debug)]
pub struct DeviceFiles {
    pub(crate) data_directory: PathBuf,
    newest_work_turn: Mutex<()>,
}

impl DeviceFiles {
    pub fn open(data_directory: &Path) -> Result<Self, NodeError> {
        fs::create_dir_all(data_directory)?;
        Ok(Self {
            data_directory: data_directory.to_path_buf(),
            newest_work_turn: Mutex::new(()),
        })
    }

    #[must_use]
    pub fn identity_path(&self) -> PathBuf {
        self.data_directory.join(IDENTITY_FILE_NAME)
    }

    #[must_use]
    pub fn sealed_identity_path(&self) -> PathBuf {
        self.data_directory.join(SEALED_IDENTITY_FILE_NAME)
    }

    #[must_use]
    pub fn hardware_key_path(&self) -> PathBuf {
        self.data_directory.join(HARDWARE_KEY_FILE_NAME)
    }

    pub fn load_account(&self) -> Result<Option<AccountView>, NodeError> {
        let path = self.data_directory.join(ACCOUNT_FILE_NAME);
        read_device_record(&path, ACCOUNT_RECORD_NAME)
    }

    pub fn save_account(
        &self,
        account: &AccountView,
    ) -> Result<(), NodeError> {
        write_json_file(&self.data_directory.join(ACCOUNT_FILE_NAME), account)
    }

    pub fn load_app_server(
        &self,
    ) -> Result<Option<AppServerRecord>, NodeError> {
        let path = self.data_directory.join(SERVER_FILE_NAME);
        read_device_record(&path, SERVER_RECORD_NAME)
    }

    pub fn save_app_server(
        &self,
        app_server: &AppServerRecord,
    ) -> Result<(), NodeError> {
        write_json_file(
            &self.data_directory.join(SERVER_FILE_NAME),
            app_server,
        )
    }

    pub fn load_server_group(&self) -> Result<Option<ServerGroup>, NodeError> {
        let path = self.data_directory.join(SERVER_GROUP_FILE_NAME);
        read_device_record(&path, SERVER_GROUP_RECORD_NAME)
    }

    pub fn save_server_group(
        &self,
        server_group: &ServerGroup,
    ) -> Result<(), NodeError> {
        let path = self.data_directory.join(SERVER_GROUP_FILE_NAME);
        write_json_file(&path, server_group)
    }

    #[must_use]
    pub fn hosted_server_directory(&self) -> PathBuf {
        self.data_directory.join(HOSTED_SERVER_DIRECTORY_NAME)
    }

    #[must_use]
    pub fn trusted_devices_path(&self) -> PathBuf {
        self.data_directory.join(TRUSTED_DEVICES_FILE_NAME)
    }

    #[must_use]
    pub fn network_reach_path(&self) -> PathBuf {
        self.data_directory.join(NETWORK_REACH_FILE_NAME)
    }

    #[must_use]
    pub fn link_port_path(&self) -> PathBuf {
        self.data_directory.join(LINK_PORT_FILE_NAME)
    }

    #[must_use]
    pub fn hosted_server_record_path(&self) -> PathBuf {
        self.data_directory.join(HOSTED_SERVER_FILE_NAME)
    }

    pub fn load_hosted_server(
        &self,
    ) -> Result<Option<HostedServerRecord>, NodeError> {
        let path = self.hosted_server_record_path();
        read_device_record(&path, HOSTED_SERVER_RECORD_NAME)
    }

    pub fn save_hosted_server(
        &self,
        hosted_server: &HostedServerRecord,
    ) -> Result<(), NodeError> {
        write_json_file(&self.hosted_server_record_path(), hosted_server)
    }

    pub fn load_pending_join(&self) -> Result<Option<PendingJoin>, NodeError> {
        let path = self.data_directory.join(PENDING_JOIN_FILE_NAME);
        read_device_record(&path, PENDING_JOIN_RECORD_NAME)
    }

    pub fn save_pending_join(
        &self,
        pending_join: &PendingJoin,
    ) -> Result<(), NodeError> {
        let path = self.data_directory.join(PENDING_JOIN_FILE_NAME);
        write_json_file(&path, pending_join)
    }

    pub fn remove_pending_join(&self) -> Result<(), NodeError> {
        let path = self.data_directory.join(PENDING_JOIN_FILE_NAME);
        remove_file_if_present(&path)?;
        Ok(())
    }

    pub fn load_agent_offers(
        &self,
    ) -> Result<Option<Vec<AgentPlace>>, NodeError> {
        let path = self.data_directory.join(AGENT_PLACE_FILE_NAME);
        let stored: Option<StoredOffers> =
            read_device_record(&path, AGENT_PLACE_RECORD_NAME)?;
        Ok(stored.map(StoredOffers::into_offers))
    }

    pub fn save_agent_offers(
        &self,
        chosen_offers: &ChosenOffers,
    ) -> Result<(), NodeError> {
        let path = self.data_directory.join(AGENT_PLACE_FILE_NAME);
        write_json_file(&path, chosen_offers)
    }

    pub fn remove_device_records(&self) -> Result<(), NodeError> {
        for file_name in DEVICE_RECORD_FILE_NAMES {
            remove_file_if_present(&self.data_directory.join(file_name))?;
        }
        Ok(())
    }
}

pub fn read_device_record<Stored: DeserializeOwned>(
    path: &Path,
    record_name: &'static str,
) -> Result<Option<Stored>, NodeError> {
    read_json_file(path)
        .map_err(|problem| name_damaged_record(problem, record_name))
}

fn name_damaged_record(
    problem: NodeError,
    record_name: &'static str,
) -> NodeError {
    if matches!(problem, NodeError::Json(_)) {
        return NodeError::DamagedRecord(record_name);
    }
    problem
}

pub fn read_json_file<Stored: DeserializeOwned>(
    path: &Path,
) -> Result<Option<Stored>, NodeError> {
    let stored_bytes = match fs::read(path) {
        Ok(stored_bytes) => stored_bytes,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(NodeError::Storage(error)),
    };
    let stored_value = serde_json::from_slice(&stored_bytes)?;
    Ok(Some(stored_value))
}

pub fn write_json_file<Stored: Serialize>(
    path: &Path,
    stored_value: &Stored,
) -> Result<(), NodeError> {
    let stored_bytes = serde_json::to_vec_pretty(stored_value)?;
    replace_file_atomically(path, &stored_bytes, &new_file_options())?;
    Ok(())
}
