use std::path::{Path, PathBuf};
use std::sync::Arc;

use agon_modules::devices::{
    HardwareKeyKind, IdentityStoreError, NodeConfiguration, SecureHardware,
};
use agon_start_device::node_runtime::NodeRuntime;
use serde_json::{Value, json};
use tempfile::TempDir;
use zeroize::Zeroizing;

use crate::support::error_description::describe;
use crate::support::json_text::read_text;
use crate::support::reply_success::read_success;
use crate::support::requirements::fleet::Fleet;
use crate::support::requirements::watched_runs::{
    find_device_id, find_listed_device,
};
use crate::support::words_confirmation::confirm_words_of;

pub const PLAIN_FILE: &str = "file";
pub const HARDWARE_OR_FILE: &str = "hardware_or_file";
const PLAIN_KEY_FILE_NAME: &str = "device-identity.key";
const RUNNER_ROLE: &str = "runner";
const CHIP_SECRET: [u8; 32] = [7; 32];
const FOREIGN_HANDLE: &str = "the key was made by another chip";

pub const OWN_CHIP: TestChip = TestChip {
    key_handle: b"a handle only this chip can use",
};
pub const NEW_CHIP: TestChip = TestChip {
    key_handle: b"a handle only the new chip can use",
};

#[derive(Clone, Copy, Debug)]
pub struct TestChip {
    key_handle: &'static [u8],
}

impl SecureHardware for TestChip {
    fn key_kind(&self) -> HardwareKeyKind {
        HardwareKeyKind::Tpm
    }

    fn make_key(&self) -> Result<Vec<u8>, IdentityStoreError> {
        Ok(self.key_handle.to_vec())
    }

    fn derive_store_key(
        &self,
        key_handle: &[u8],
    ) -> Result<Zeroizing<[u8; 32]>, IdentityStoreError> {
        if key_handle != self.key_handle {
            let problem = FOREIGN_HANDLE.to_owned();
            return Err(IdentityStoreError::SecureHardware(problem));
        }
        Ok(Zeroizing::new(CHIP_SECRET))
    }
}

#[derive(Debug)]
pub struct ChipMachine {
    pub name: String,
    pub pairing_replies: Vec<Value>,
    runtime: NodeRuntime,
    data_folder: Arc<TempDir>,
}

impl ChipMachine {
    pub fn start(
        name: &str,
        identity_store: &str,
        chip: Option<Arc<dyn SecureHardware>>,
    ) -> Result<Self, String> {
        let data_folder = Arc::new(TempDir::new().map_err(describe)?);
        let settings = json!({ "identity_store": identity_store });
        Self::start_on_folder(name, data_folder, settings, chip)
    }

    pub fn start_on_folder(
        name: &str,
        data_folder: Arc<TempDir>,
        mut settings: Value,
        chip: Option<Arc<dyn SecureHardware>>,
    ) -> Result<Self, String> {
        settings["data_directory"] = json!(data_folder.path());
        settings["machine_identity"] = json!({ "named": name });
        settings["link_network"] = json!("this_computer");
        settings["runner"] = json!("off");
        let configuration =
            NodeConfiguration::from_json(&settings.to_string())
                .map_err(describe)?;
        let runtime = NodeRuntime::start_on_hardware(&configuration, chip)
            .map_err(describe)?;
        Ok(Self {
            name: name.to_owned(),
            pairing_replies: Vec::new(),
            runtime,
            data_folder,
        })
    }

    pub fn run(&self, command: &Value) -> Result<Value, String> {
        let reply_text = self.runtime.handle_command(&command.to_string());
        let reply: Value =
            serde_json::from_str(&reply_text).map_err(describe)?;
        read_success(&reply)
    }

    pub fn data_folder(&self) -> &Path {
        self.data_folder.path()
    }

    pub fn leave_data_folder(self) -> Arc<TempDir> {
        self.data_folder
    }

    pub fn plain_key_path(&self) -> PathBuf {
        self.data_folder().join(PLAIN_KEY_FILE_NAME)
    }

    pub fn pair(&mut self, fleet: &Fleet) -> Result<(), String> {
        let session = fleet.start_pairing_session()?;
        let joining = self.run(&json!({
            "command": "join_with_code",
            "server_address": fleet.server.address,
            "code": read_text(&session, "/display_code")?,
            "device_name": self.name,
            "role": RUNNER_ROLE,
        }))?;
        let request = fleet.run(&json!({
            "command": "pairing_request",
            "code": session["code"],
        }))?;
        let ask_status = json!({ "command": "join_status" });
        let waiting_status = self.run(&ask_status)?;
        self.run(&confirm_words_of(&waiting_status))?;
        let approval = fleet.run(&json!({
            "command": "approve_pairing",
            "code": session["code"],
            "workspace_ids": [fleet.workspace_id],
        }))?;
        let status = self.run(&ask_status)?;
        if status["state"] != "approved" {
            return Err(format!("the join ended as {status}"));
        }
        self.pairing_replies =
            vec![session, joining, request, waiting_status, approval, status];
        Ok(())
    }

    pub fn read_key_kind(&self, fleet: &Fleet) -> Result<String, String> {
        let device_id = find_device_id(fleet, &self.name)?;
        let device = find_listed_device(fleet, "id", &device_id)?;
        let device = device.ok_or("the machine is not listed")?;
        read_text(&device, "/key_kind")
    }
}
