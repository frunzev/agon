#[path = "node/support/error_description.rs"]
mod error_description;
#[path = "node/support/pairing_code_samples.rs"]
mod pairing_code_samples;
#[path = "node/support/property_failure.rs"]
mod property_failure;
#[path = "node/support/runtime_configuration.rs"]
mod runtime_configuration;
#[path = "node/support/runtime_replies.rs"]
mod runtime_replies;

use std::time::{Duration, Instant};

use orchestration_node::node_configuration::NodeConfiguration;
use orchestration_node::node_runtime::NodeRuntime;
use proptest::prelude::*;
use serde_json::{Value, json};
use tempfile::TempDir;

use crate::error_description::describe;
use crate::pairing_code_samples::displayed_code_strategy;
use crate::property_failure::fail;
use crate::runtime_configuration::configure_runtime_node;
use crate::runtime_replies::send_command;

const NO_SERVER_ACCEPTED_CODE: &str = "no app server accepted the code";
const SEARCH_LIMIT: Duration = Duration::from_secs(30);
const SEARCH_CASES: u32 = 1;

fn search_without_any_server(code: &str) -> Result<(Value, Duration), String> {
    let data_directory = TempDir::new().map_err(describe)?;
    let choices = configure_runtime_node(data_directory.path());
    let configuration = NodeConfiguration::from_json(&choices.to_string())
        .map_err(describe)?;
    let joining = NodeRuntime::start_on_hardware(&configuration, None)
        .map_err(describe)?;
    let join_command = json!({
        "command": "join_with_code",
        "code": code,
        "device_name": "joining-laptop",
        "role": "client",
    });

    let started = Instant::now();
    let reply = send_command(&joining, &join_command);
    Ok((reply, started.elapsed()))
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(SEARCH_CASES))]

    #[test]
    fn test_join_first_accepting_server_property_a_quiet_search_ends_early(
        code in displayed_code_strategy(),
    ) {
        let (reply, searched_for) =
            search_without_any_server(&code).map_err(fail)?;

        prop_assert_eq!(&reply["error"], NO_SERVER_ACCEPTED_CODE);
        prop_assert!(searched_for < SEARCH_LIMIT, "{:?}", searched_for);
    }
}
