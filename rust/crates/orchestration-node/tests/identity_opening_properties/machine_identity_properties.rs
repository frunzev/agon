use orchestration_security::machine_fingerprints::{
    fingerprint_machine, is_machine_fingerprint,
};
use proptest::prelude::*;
use serde_json::{Value, json};
use tempfile::TempDir;

use crate::support::hardware_node::HardwareNode;
use crate::support::test_device::fail;
use crate::support::test_server::TestServer;

const MACHINE_CASES: u32 = 3;
const MACHINE_FIELD: &str = "machine_identity";
const THIS_MACHINE: &str = "this_machine";
const MACHINE_NAME_PATTERN: &str = "[a-zA-Z0-9 /-]{1,40}";

fn register_machine(machine_identity: Value) -> Result<Value, String> {
    let directory = TempDir::new().map_err(|error| error.to_string())?;
    let server = TestServer::start()?;
    let changed_fields = [(MACHINE_FIELD, machine_identity)];
    let node = HardwareNode::start(directory.path(), None, &changed_fields)?;
    node.create_account(&server)?;
    let device = node.read_only_device()?;
    Ok(device["machine_fingerprint"].clone())
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(MACHINE_CASES))]

    #[test]
    fn test_find_machine_fingerprint_property_a_name_is_only_sent_hashed(
        machine_name in MACHINE_NAME_PATTERN,
    ) {
        let registered = register_machine(json!({ "named": machine_name }))
            .map_err(fail)?;

        let expected = fingerprint_machine(&machine_name);
        prop_assert_eq!(registered, json!(expected));
    }

    #[test]
    fn test_find_machine_fingerprint_property_no_name_gives_no_fingerprint(
        _seed in any::<u8>(),
    ) {
        let registered =
            register_machine(json!({ "named": "" })).map_err(fail)?;

        prop_assert_eq!(registered, Value::Null);
    }

    #[test]
    fn test_read_machine_id_property_this_machine_stays_the_same(
        _seed in any::<u8>(),
    ) {
        let first = register_machine(json!(THIS_MACHINE)).map_err(fail)?;
        let second = register_machine(json!(THIS_MACHINE)).map_err(fail)?;

        let fingerprint = first.as_str().unwrap_or_default();
        prop_assert!(is_machine_fingerprint(fingerprint));
        prop_assert_eq!(&first, &second);
    }
}
