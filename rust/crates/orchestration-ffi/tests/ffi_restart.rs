#![cfg(feature = "app-server")]

#[path = "../../orchestration-node/tests/node/support/free_port.rs"]
mod free_port;
#[path = "support/hosting_request.rs"]
mod hosting_request;
mod support;

use free_port::pick_free_port;
use hosting_request::ask_to_host;
use proptest::prelude::*;
use serde_json::{Value, json};
use support::replies::{handle_bytes, is_defined_reply};
use support::starting::start_with;
use tempfile::TempDir;

const RESTART_CASES: u32 = 3;
const STATUS_COMMAND: &[u8] = br#"{"command":"status"}"#;

fn hosting_configuration(data_directory: &TempDir, port: u16) -> Value {
    json!({
        "data_directory": data_directory.path(),
        "machine_identity": { "named": data_directory.path() },
        "identity_store": "hardware_or_file",
        "link_network": "this_computer",
        "runner": "off",
        "app_server_port": port,
    })
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(RESTART_CASES))]

    #[test]
    fn test_orchestration_start_property_restarting_a_hosting_node_succeeds(
        workspace_name in "[a-z]{3,12}",
        restarts in 1_usize..3,
    ) {
        let data_directory = TempDir::new()
            .map_err(|error| TestCaseError::fail(error.to_string()))?;
        let port = pick_free_port().map_err(TestCaseError::fail)?;
        let configuration = hosting_configuration(&data_directory, port);

        let first_start = start_with(&configuration);
        prop_assert_eq!(first_start, json!({ "ok": null }));
        let hosted = ask_to_host(&workspace_name);
        prop_assert!(hosted["ok"].is_object(), "{}", hosted);

        for _ in 0..restarts {
            let restart = start_with(&configuration);
            prop_assert_eq!(restart, json!({ "ok": null }));
            let status = handle_bytes(STATUS_COMMAND);
            prop_assert!(is_defined_reply(&status));
            prop_assert!(
                status["ok"]["hosted_server_address"].is_string(),
                "{}",
                status
            );
        }
    }
}
