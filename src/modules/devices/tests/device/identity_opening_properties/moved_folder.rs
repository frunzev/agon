use std::collections::BTreeSet;
use std::fs;
use std::sync::Arc;

use agon_modules::devices::NodeError;
use proptest::collection::btree_set;
use proptest::prelude::*;
use proptest::test_runner::TestCaseError;
use serde_json::{Value, json};
use tempfile::TempDir;

use crate::device::identity_opening_properties::fake_hardware::{
    FakeHardware, StumblingHardware, working_hardware,
};
use crate::device::identity_opening_properties::identity_files::{
    StoreKey, plant,
};
use crate::support::hardware_node::{HardwareNode, NodeHardware};
use crate::support::property_failure::fail;
use crate::support::test_server::TestServer;

pub const REFUSE: &str = "refuse";
pub const SET_ASIDE: &str = "set_aside";
const HARDWARE_OR_FILE: &str = "hardware_or_file";
const MOST_PLANTED_FILES: usize = 8;

pub type FileNames = BTreeSet<String>;

#[derive(Clone, Debug)]
pub struct KeyedDevice {
    hardware: NodeHardware,
    identity_store: Value,
    key: Option<StoreKey>,
}

impl KeyedDevice {
    pub fn with_chip(chip: &FakeHardware) -> Self {
        Self {
            hardware: Some(chip.share()),
            identity_store: json!(HARDWARE_OR_FILE),
            key: Some(chip.chip_secret),
        }
    }

    pub fn with_stumbling_chip(
        chip: &FakeHardware,
        failing_request: usize,
    ) -> Self {
        let stumbling_chip =
            StumblingHardware::new(chip.clone(), failing_request);
        Self {
            hardware: Some(Arc::new(stumbling_chip)),
            ..Self::with_chip(chip)
        }
    }

    pub fn with_given_key(key: StoreKey) -> Self {
        let key_text = hex::encode(key);
        Self {
            hardware: None,
            identity_store: json!({ "encrypted_file": { "key": key_text } }),
            key: Some(key),
        }
    }

    fn without_chip() -> Self {
        Self {
            hardware: None,
            identity_store: json!(HARDWARE_OR_FILE),
            key: None,
        }
    }

    pub fn start_in(
        &self,
        folder: &TempDir,
        other_device_data: &str,
    ) -> Result<HardwareNode, String> {
        let hardware = self.hardware.clone();
        let changed_fields = [
            ("identity_store", self.identity_store.clone()),
            ("other_device_data", json!(other_device_data)),
        ];
        HardwareNode::start(folder.path(), hardware, &changed_fields)
    }

    pub fn leave_paired_folder(
        &self,
        file_names: &FileNames,
    ) -> Result<TempDir, TestCaseError> {
        let folder = TempDir::new().map_err(fail)?;
        let server = TestServer::start().map_err(fail)?;
        let node = self.start_in(&folder, REFUSE).map_err(fail)?;
        node.create_account(&server).map_err(fail)?;
        drop(node);

        for file_name in file_names {
            let path = folder.path().join(file_name);
            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent).map_err(fail)?;
            }
            plant(&path, file_name.as_bytes())?;
        }
        Ok(folder)
    }
}

fn sealing_device() -> impl Strategy<Value = KeyedDevice> {
    prop_oneof![
        working_hardware().prop_map(|chip| KeyedDevice::with_chip(&chip)),
        any::<StoreKey>().prop_map(KeyedDevice::with_given_key),
    ]
}

pub fn any_device() -> impl Strategy<Value = KeyedDevice> {
    prop_oneof![sealing_device(), Just(KeyedDevice::without_chip())]
}

pub fn two_devices() -> impl Strategy<Value = (KeyedDevice, KeyedDevice)> {
    (sealing_device(), any_device()).prop_filter(
        "the devices have different keys",
        |(old_device, new_device)| old_device.key != new_device.key,
    )
}

pub fn planted_file_names() -> impl Strategy<Value = FileNames> {
    let file_name = prop_oneof![
        "worktrees/[a-z]{1,8}/[a-z]{1,8}",
        "repository-cache/[a-z]{1,8}/[a-z]{1,8}",
        "hosted-app-server/[a-z]{1,8}",
        "planted-[a-z]{1,8}[.]json",
    ];
    btree_set(file_name, 0..MOST_PLANTED_FILES)
}

pub fn is_refused(started: Result<HardwareNode, String>) -> bool {
    let expected = NodeError::OtherDeviceData.to_string();
    started.is_err_and(|refusal| refusal == expected)
}
