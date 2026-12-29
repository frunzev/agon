use orchestration_node::identity_store::{FileIdentityStore, IdentityStore};
use orchestration_node::node_error::NodeError;
use orchestration_security::identity::DeviceIdentity;
use orchestration_security::pairing::PairingCode;
use proptest::prelude::*;
use serde_json::{Value, json};
use tempfile::TempDir;

use crate::identity_opening_properties::fake_hardware::{
    create_device_id, open_preferring_hardware, working_hardware,
};
use crate::identity_opening_properties::identity_files::{
    PLAIN_IDENTITY_FILE_NAME, StoreKey,
};
use crate::support::hardware_node::{HardwareNode, NodeHardware};
use crate::support::test_device::fail;
use crate::support::test_server::TestServer;

const PAIRING_CASES: u32 = 2;
const STORE_FIELD: &str = "identity_store";
const HARDWARE_OR_FILE: &str = "hardware_or_file";
const PLAIN_FILE: &str = "file";
const SOFTWARE_KEY_KIND: &str = "software";

fn register_device(
    directory: &TempDir,
    hardware: NodeHardware,
    identity_store: Value,
) -> Result<Value, String> {
    let server = TestServer::start()?;
    let changed_fields = [(STORE_FIELD, identity_store)];
    let node =
        HardwareNode::start(directory.path(), hardware, &changed_fields)?;
    node.create_account(&server)?;
    node.read_only_device()
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(PAIRING_CASES))]

    #[test]
    fn test_prepare_pairing_identity_property_replaces_an_unsealed_identity(
        hardware in working_hardware(),
    ) {
        let directory = TempDir::new().map_err(fail)?;
        let plain_path = directory.path().join(PLAIN_IDENTITY_FILE_NAME);
        let earlier = DeviceIdentity::generate().map_err(fail)?;
        let plain_store = FileIdentityStore::new(plain_path.clone());
        plain_store.save_identity(&earlier).map_err(fail)?;

        let device = register_device(
            &directory,
            Some(hardware.share()),
            json!(HARDWARE_OR_FILE),
        )
        .map_err(fail)?;

        prop_assert_ne!(&device["id"], &json!(earlier.device_id().0));
        prop_assert_eq!(&device["key_kind"], &json!(hardware.key_kind));
        prop_assert!(!plain_path.exists());
    }

    #[test]
    fn test_prepare_pairing_identity_property_keeps_a_sealed_identity(
        hardware in working_hardware(),
    ) {
        let directory = TempDir::new().map_err(fail)?;
        let node =
            open_preferring_hardware(&directory, Some(hardware.share()))?;
        let sealed_id = create_device_id(&node)?;
        drop(node);

        let device = register_device(
            &directory,
            Some(hardware.share()),
            json!(HARDWARE_OR_FILE),
        )
        .map_err(fail)?;

        prop_assert_eq!(&device["id"], &json!(sealed_id));
        prop_assert_eq!(&device["key_kind"], &json!(hardware.key_kind));
    }

    #[test]
    fn test_key_kind_property_keys_outside_hardware_are_software(
        store_key in any::<StoreKey>(),
        is_sealed_by_given_key in any::<bool>(),
    ) {
        let directory = TempDir::new().map_err(fail)?;
        let identity_store = if is_sealed_by_given_key {
            json!({ "encrypted_file": { "key": hex::encode(store_key) } })
        } else {
            json!(HARDWARE_OR_FILE)
        };

        let device = register_device(&directory, None, identity_store)
            .map_err(fail)?;

        prop_assert_eq!(&device["key_kind"], &json!(SOFTWARE_KEY_KIND));
    }

    #[test]
    fn test_refuse_plain_file_key_property_unused_hardware_stops_pairing(
        hardware in working_hardware(),
    ) {
        let directory = TempDir::new().map_err(fail)?;
        let server = TestServer::start().map_err(fail)?;
        let changed_fields = [(STORE_FIELD, json!(PLAIN_FILE))];
        let node = HardwareNode::start(
            directory.path(),
            Some(hardware.share()),
            &changed_fields,
        )
        .map_err(fail)?;
        let code = PairingCode::generate().map_err(fail)?;

        let created = node.create_account(&server);
        let joined = node.run(&json!({
            "command": "join_with_code",
            "server_address": server.address,
            "code": code.display(),
            "device_name": "mac-mini",
            "role": "runner",
        }));

        let refusal = NodeError::PlainFileKeyRefused.to_string();
        prop_assert_eq!(created, Err(refusal.clone()));
        prop_assert_eq!(joined, Err(refusal));
        prop_assert!(server.recorded_requests().is_empty());
    }
}
