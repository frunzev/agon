use proptest::prelude::*;
use serde_json::{Value, json};

use crate::support::command_handler_properties::command_shapes::AGENT_LOGIN_SHAPES;
use crate::support::command_handler_properties::handler_desk::{
    NOT_A_RUNNER_PROBLEM, list_object_keys, read_error_kind,
    read_reply_problem, shared_fresh_device, sorted_texts,
};
use crate::support::command_handler_properties::shape_checks::shape_strategy;
use crate::support::login_runner::{
    ClaudePresence, LoginRunner, local_sandbox,
};
use crate::support::property_failure::fail;

const LOGIN_CASES: u32 = 2;
const RUNNERLESS_CASES: u32 = 2;
const API_KEY_PATTERN: &str = "[A-Za-z0-9_-]{8,40}";
const CREDENTIAL_FILE_NAME: &str = "agent-credential.key";
const STATUS_FIELDS: [&str; 7] = [
    "claude_login",
    "codex_login",
    "gemini_login",
    "container_credential",
    "container_logins",
    "extra_logins",
    "left_logins",
];

fn start_login_runner() -> Result<LoginRunner, TestCaseError> {
    LoginRunner::start(&local_sandbox(), ClaudePresence::Installed)
        .map_err(fail)
}

fn save_api_key(runner: &LoginRunner, api_key: &str) -> Result<Value, String> {
    runner.run(&json!({ "command": "save_agent_api_key", "api_key": api_key }))
}

fn read_status_after_saving(
    api_key: Option<&str>,
) -> Result<Value, TestCaseError> {
    let runner = start_login_runner()?;
    if let Some(api_key) = api_key {
        save_api_key(&runner, api_key).map_err(fail)?;
    }

    runner.read_login_status().map_err(fail)
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(RUNNERLESS_CASES))]

    #[test]
    fn test_handle_agent_login_command_property_needs_a_runner(
        shape in shape_strategy(&AGENT_LOGIN_SHAPES),
    ) {
        let device = shared_fresh_device()?;

        let reply = device.send(&shape.build_command());

        prop_assert_eq!(read_reply_problem(&reply), NOT_A_RUNNER_PROBLEM);
        prop_assert_eq!(read_error_kind(&reply), None);
        let credential_path =
            device.data_directory.path().join(CREDENTIAL_FILE_NAME);
        prop_assert!(!credential_path.exists());
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(LOGIN_CASES))]

    #[test]
    fn test_agent_login_status_view_property_has_the_dart_fields(
        api_key in prop::option::of(API_KEY_PATTERN),
    ) {
        let status = read_status_after_saving(api_key.as_deref())?;

        let expected_fields = sorted_texts(&STATUS_FIELDS);
        prop_assert_eq!(list_object_keys(&status), expected_fields);
    }
}
