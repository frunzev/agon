#[path = "support/hosting_request.rs"]
mod hosting_request;
#[path = "support/node_turn.rs"]
mod node_turn;
mod support;

use std::sync::MutexGuard;

use proptest::prelude::*;
use serde_json::{Value, json};
use tempfile::TempDir;

use hosting_request::ask_to_host;
use node_turn::{STATUS_COMMAND, take_the_node};
use support::replies::{handle_bytes, is_defined_reply};
use support::starting::start_with;

const HOSTING_CASES: u32 = 8;
const HOSTING_UNAVAILABLE: &str = "this device cannot host the app server";

struct HostingAttempt {
    _node_turn: MutexGuard<'static, ()>,
    _data_directory: TempDir,
    started: Value,
    reply: Value,
    status: Value,
}

fn try_to_host(workspace_name: &str) -> Result<HostingAttempt, TestCaseError> {
    let node_turn = take_the_node();
    let data_directory = TempDir::new()
        .map_err(|error| TestCaseError::fail(error.to_string()))?;
    let started = start_with(&json!({
        "data_directory": data_directory.path(),
        "machine_identity": { "named": data_directory.path() },
        "identity_store": "hardware_or_file",
        "link_network": "this_computer",
        "runner": "off",
    }));

    let reply = ask_to_host(workspace_name);
    let status = handle_bytes(STATUS_COMMAND);

    Ok(HostingAttempt {
        _node_turn: node_turn,
        _data_directory: data_directory,
        started,
        reply,
        status,
    })
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(HOSTING_CASES))]

    #[cfg(not(feature = "app-server"))]
    #[test]
    fn test_create_hosted_account_property_phones_refuse_to_host(
        workspace_name in "[a-z]{1,12}",
    ) {
        let attempt = try_to_host(&workspace_name)?;

        prop_assert_eq!(attempt.started, json!({ "ok": null }));
        let refusal = json!({ "error": HOSTING_UNAVAILABLE });
        prop_assert_eq!(attempt.reply, refusal);
        prop_assert!(is_defined_reply(&attempt.status));
    }

    #[cfg(feature = "app-server")]
    #[test]
    fn test_create_hosted_account_property_bad_names_fail_before_hosting(
        workspace_name in "[A-Z ]{1,12}",
    ) {
        let attempt = try_to_host(&workspace_name)?;

        let reply = &attempt.reply;
        let hosted_address = &attempt.status["ok"]["hosted_server_address"];
        prop_assert_eq!(&attempt.started, &json!({ "ok": null }));
        prop_assert!(is_defined_reply(reply));
        prop_assert!(reply["error"].is_string(), "{}", reply);
        prop_assert_ne!(&reply["error"], &json!(HOSTING_UNAVAILABLE));
        prop_assert_eq!(hosted_address, &Value::Null);
    }
}
