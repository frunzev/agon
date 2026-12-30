use proptest::prelude::*;
use proptest::sample::select;
use serde_json::{Value, json};

use crate::featureless_node::{FEATURELESS_CASES, FeaturelessNode};
use crate::support::property_failure::fail;
use crate::support::test_server::TestServer;
use crate::work_command_featureless_properties::runner_joining::join_as_runner;

const HOSTING_UNAVAILABLE: &str = "this device cannot host the app server";
const RUNNER_ROLE: &str = "runner";
const ROLE_NAMES: [&str; 3] = ["client", RUNNER_ROLE, "client_and_runner"];
const MOST_ATTEMPTS: usize = 3;
const BACKUP_COMMANDS: [&str; 3] = [
    "start_server_backup",
    "stop_server_backup",
    "take_over_app_server",
];
const HOSTED_SERVER_DIRECTORY: &str = "hosted-app-server";

fn create_account_with_role(
    node: &FeaturelessNode,
    server: &TestServer,
    role: &str,
) -> Result<Value, String> {
    node.run(&json!({
        "command": "create_account",
        "server_address": server.address,
        "setup_code": server.read_setup_code()?,
        "device_name": "air-laptop",
        "role": role,
        "workspace_name": "acme",
    }))
}

fn start_node_with_role(
    server: &TestServer,
    role: &str,
) -> Result<FeaturelessNode, String> {
    let node = FeaturelessNode::start()?;
    if role == RUNNER_ROLE {
        join_as_runner(&node, server)?;
    } else {
        create_account_with_role(&node, server, role)?;
    }
    Ok(node)
}

fn refuse_every_attempt(
    node: &FeaturelessNode,
    command_name: &str,
    attempts: usize,
) -> Result<(), TestCaseError> {
    for _ in 0..attempts {
        let refused = node.run(&json!({ "command": command_name }));
        prop_assert_eq!(refused, Err(HOSTING_UNAVAILABLE.to_owned()));
    }
    Ok(())
}

fn refuse_with_role(
    command_name: &str,
    role: &str,
    attempts: usize,
) -> Result<(), TestCaseError> {
    let server = TestServer::start().map_err(fail)?;
    let node = start_node_with_role(&server, role).map_err(fail)?;
    let silent_server = server.become_silent().map_err(fail)?;

    refuse_every_attempt(&node, command_name, attempts)?;

    prop_assert!(!silent_server.was_called());
    Ok(())
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(FEATURELESS_CASES))]

    #[test]
    fn test_handle_server_backup_command_property_every_role_is_refused(
        role in select(ROLE_NAMES.to_vec()),
        attempts in 1..=MOST_ATTEMPTS,
    ) {
        for command_name in BACKUP_COMMANDS {
            refuse_with_role(command_name, role, attempts)?;
        }
    }

    #[test]
    fn test_handle_server_backup_command_property_no_account_is_refused(
        attempts in 1..=MOST_ATTEMPTS,
    ) {
        let node = FeaturelessNode::start().map_err(fail)?;

        for command_name in BACKUP_COMMANDS {
            refuse_every_attempt(&node, command_name, attempts)?;
        }
    }

    #[test]
    fn test_handle_server_backup_command_property_leaves_no_server_files(
        attempts in 1..=MOST_ATTEMPTS,
    ) {
        let node = FeaturelessNode::start().map_err(fail)?;

        for command_name in BACKUP_COMMANDS {
            refuse_every_attempt(&node, command_name, attempts)?;
        }

        let hosted_directory =
            node.data_directory.path().join(HOSTED_SERVER_DIRECTORY);
        prop_assert!(!hosted_directory.exists());
    }
}
