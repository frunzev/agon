use proptest::prelude::*;
use serde_json::{Value, json};

use crate::featureless_node::{
    ERROR_KIND_FIELD, FEATURELESS_CASES, FeaturelessNode, create_account,
};
use crate::support::property_failure::fail;
use crate::support::test_server::TestServer;

const HOSTING_UNAVAILABLE: &str = "this device cannot host the app server";
const HOSTED_ACCOUNT_COMMAND: &str = "create_hosted_account";
const STATUS_COMMAND: &str = "status";
const HOSTED_ADDRESS_FIELD: &str = "hosted_server_address";
const ROLE_NAMES: [&str; 3] = ["client", "runner", "client_and_runner"];
const NAME_PATTERN: &str = "\\PC{0,12}";
const STRAY_FIELD_PATTERN: &str = "stray_[a-z]{1,8}";
const MOST_REPEATS: usize = 3;

fn hosted_account_command(
    workspace_name: &str,
    device_name: &str,
    role: &str,
) -> Value {
    json!({
        "command": HOSTED_ACCOUNT_COMMAND,
        "workspace_name": workspace_name,
        "device_name": device_name,
        "role": role,
    })
}

fn status_command() -> Value {
    json!({ "command": STATUS_COMMAND })
}

fn role_strategy() -> impl Strategy<Value = &'static str> {
    prop::sample::select(ROLE_NAMES.to_vec())
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(FEATURELESS_CASES))]

    #[test]
    fn test_run_capability_command_property_hosted_account_needs_hosting(
        workspace_name in NAME_PATTERN,
        device_name in NAME_PATTERN,
        role in role_strategy(),
    ) {
        let node = FeaturelessNode::start().map_err(fail)?;

        let reply = node.send(&hosted_account_command(
            &workspace_name,
            &device_name,
            role,
        ));

        prop_assert_eq!(&reply["error"], &json!(HOSTING_UNAVAILABLE));
        prop_assert!(reply.get(ERROR_KIND_FIELD).is_none(), "{}", reply);
    }

    #[test]
    fn test_run_capability_command_property_hosted_refusal_allows_an_account(
        role in role_strategy(),
    ) {
        let server = TestServer::start().map_err(fail)?;
        let node = FeaturelessNode::start().map_err(fail)?;
        let command = hosted_account_command("acme", "air-laptop", role);
        let refused = node.run(&command);

        let status = node.run(&status_command()).map_err(fail)?;
        let created = create_account(&node, &server);

        prop_assert_eq!(refused, Err(HOSTING_UNAVAILABLE.to_owned()));
        prop_assert_eq!(&status["account"], &Value::Null);
        prop_assert!(created.is_ok(), "{:?}", created);
    }

    #[test]
    fn test_run_capability_command_property_hosted_account_refusal_repeats(
        role in role_strategy(),
        repeat_count in 2..=MOST_REPEATS,
    ) {
        let node = FeaturelessNode::start().map_err(fail)?;
        let command = hosted_account_command("acme", "air-laptop", role);

        for _ in 0..repeat_count {
            prop_assert_eq!(
                node.run(&command),
                Err(HOSTING_UNAVAILABLE.to_owned())
            );
        }
    }

    #[test]
    fn test_run_capability_command_property_hosted_account_ignores_arguments(
        stray_field in STRAY_FIELD_PATTERN,
        stray_value in NAME_PATTERN,
    ) {
        let node = FeaturelessNode::start().map_err(fail)?;
        let mut command = json!({ "command": HOSTED_ACCOUNT_COMMAND });
        command[stray_field.as_str()] = json!(stray_value);

        let reply = node.send(&command);

        prop_assert_eq!(&reply["error"], &json!(HOSTING_UNAVAILABLE));
        prop_assert!(reply.get(ERROR_KIND_FIELD).is_none(), "{}", reply);
    }

    #[test]
    fn test_describe_status_property_a_fresh_device_hosts_no_server(
        repeat_count in 1..=MOST_REPEATS,
    ) {
        let node = FeaturelessNode::start().map_err(fail)?;

        for _ in 0..repeat_count {
            let status = node.run(&status_command()).map_err(fail)?;
            prop_assert_eq!(&status[HOSTED_ADDRESS_FIELD], &Value::Null);
        }
    }

    #[test]
    fn test_describe_status_property_an_account_hosts_no_server(
        repeat_count in 1..=MOST_REPEATS,
    ) {
        let server = TestServer::start().map_err(fail)?;
        let node = FeaturelessNode::start().map_err(fail)?;
        create_account(&node, &server).map_err(fail)?;

        for _ in 0..repeat_count {
            let status = node.run(&status_command()).map_err(fail)?;
            prop_assert!(status["account"].is_object(), "{}", status);
            prop_assert_eq!(&status[HOSTED_ADDRESS_FIELD], &Value::Null);
        }
    }

    #[test]
    fn test_describe_status_property_a_refused_hosting_hosts_no_server(
        workspace_name in NAME_PATTERN,
        device_name in NAME_PATTERN,
        role in role_strategy(),
    ) {
        let node = FeaturelessNode::start().map_err(fail)?;
        let command =
            hosted_account_command(&workspace_name, &device_name, role);
        let refused = node.run(&command);

        let status = node.run(&status_command()).map_err(fail)?;

        prop_assert_eq!(refused, Err(HOSTING_UNAVAILABLE.to_owned()));
        prop_assert_eq!(&status[HOSTED_ADDRESS_FIELD], &Value::Null);
    }
}
