#[path = "support/node_turn.rs"]
mod node_turn;
mod support;

use proptest::prelude::*;
use serde_json::{Value, json};
use tempfile::TempDir;

use node_turn::{STATUS_COMMAND, take_the_node};
use support::replies::{handle_bytes, is_defined_reply};
use support::starting::start_with;

const SETTINGS_CASES: u32 = 8;
const RUNNER_LABEL: &str = "mac";
#[cfg(not(feature = "runner"))]
const RUNNER_UNAVAILABLE: &str = "this device cannot run tasks";

fn start_with_runner(
    label: &str,
    slot_capacity: u32,
) -> Result<Value, TestCaseError> {
    let data_directory = TempDir::new()
        .map_err(|error| TestCaseError::fail(error.to_string()))?;
    Ok(start_with(&json!({
        "data_directory": data_directory.path(),
        "machine_identity": { "named": data_directory.path() },
        "identity_store": "hardware_or_file",
        "link_network": "this_computer",
        "runner": {
            "labels": [label],
            "slot_capacity": slot_capacity,
            "sandbox": { "kind": "local_process" },
        },
    })))
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(SETTINGS_CASES))]

    #[test]
    fn test_orchestration_start_property_a_runner_needs_a_slot(
        label in "[a-z]{1,8}",
    ) {
        let _node_turn = take_the_node();

        let reply = start_with_runner(&label, 0)?;

        prop_assert!(reply["error"].is_string(), "{}", reply);
    }

    #[cfg(not(feature = "runner"))]
    #[test]
    fn test_orchestration_start_property_runner_sections_are_refused(
        slot_capacity in 1_u32..8,
    ) {
        let _node_turn = take_the_node();

        let reply = start_with_runner(RUNNER_LABEL, slot_capacity)?;

        prop_assert_eq!(reply, json!({ "error": RUNNER_UNAVAILABLE }));
        let status = handle_bytes(STATUS_COMMAND);
        prop_assert!(is_defined_reply(&status));
    }

    #[cfg(feature = "runner")]
    #[test]
    fn test_orchestration_start_property_runner_sections_start(
        slot_capacity in 1_u32..8,
    ) {
        let _node_turn = take_the_node();

        let reply = start_with_runner(RUNNER_LABEL, slot_capacity)?;

        prop_assert_eq!(reply, json!({ "ok": null }));
        let status = handle_bytes(STATUS_COMMAND);
        prop_assert!(is_defined_reply(&status));
        prop_assert!(status["ok"].is_object(), "{}", status);
    }
}
