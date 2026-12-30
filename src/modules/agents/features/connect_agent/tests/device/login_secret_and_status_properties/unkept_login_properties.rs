use proptest::prelude::*;
use serde_json::Value;

use crate::connect_agent::device::agent_login_properties::extra_login_steps::{
    NUMBERS, ask_for_extra_login, list_extra_numbers, list_kept_names,
    locate_subscriptions, start_extra_login,
};
use crate::connect_agent::device::login_secret_and_status_properties::login_records::{
    CLAUDE_LOGIN_FIELD, CREDENTIAL_KIND_FIELD, FAILED_STATE, TERMINAL_PROBLEM,
    UNKNOWN_LOGIN, read_status,
};
use crate::support::agent_login_properties::login_steps::{
    CONTAINER_PLACE, any_login_code, enter_login_code, finish_login,
    start_nodes,
};
use crate::support::login_runner::{
    ClaudePresence, LoginRunner, local_sandbox,
};
use crate::support::property_failure::fail;
use crate::support::server_hosting_backup_properties::folder_locks::{
    OPEN_FOLDER_MODE, READ_ONLY_FOLDER_MODE, set_folder_mode,
};

const UNKEPT_CASES: u32 = 1;
const LONG_CODE_PATTERN: &str = "[A-Za-z0-9_-]{20,40}";
const CLAUDE_CODE: &str = "claude_code";

fn start_with_unexecutable_claude() -> Result<LoginRunner, TestCaseError> {
    LoginRunner::start(&local_sandbox(), ClaudePresence::NotExecutable)
        .map_err(fail)
}

fn read_failed_login_problem(ending: &Value) -> Result<&str, TestCaseError> {
    let problem = ending["problem"].as_str().unwrap_or_default();
    prop_assert_eq!(&ending["state"], FAILED_STATE);
    prop_assert!(!problem.is_empty(), "{ending}");
    Ok(problem)
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(UNKEPT_CASES))]

    #[test]
    fn test_settle_property_an_unkept_token_fails_the_login(
        code in LONG_CODE_PATTERN,
    ) {
        let nodes = start_nodes()?;
        let data_folder = nodes.data.path();

        set_folder_mode(data_folder, READ_ONLY_FOLDER_MODE).map_err(fail)?;
        let ending = finish_login(&nodes, CONTAINER_PLACE, &code);
        set_folder_mode(data_folder, OPEN_FOLDER_MODE).map_err(fail)?;

        let ending = ending?;
        let problem = read_failed_login_problem(&ending)?;
        prop_assert!(!problem.contains(&code), "{problem}");
        let status = read_status(&nodes)?;
        prop_assert_eq!(&status[CREDENTIAL_KIND_FIELD], &Value::Null);
    }

    #[test]
    fn test_settle_subscription_property_an_unkept_login_says_why_it_failed(
        number in NUMBERS,
        code in any_login_code(),
    ) {
        let nodes = start_nodes()?;
        start_extra_login(&nodes, number)?;
        let subscriptions = locate_subscriptions(&nodes);

        set_folder_mode(&subscriptions, READ_ONLY_FOLDER_MODE).map_err(fail)?;
        let ending = enter_login_code(&nodes, &code);
        set_folder_mode(&subscriptions, OPEN_FOLDER_MODE).map_err(fail)?;

        read_failed_login_problem(&ending?)?;
        prop_assert!(list_extra_numbers(&nodes)?.is_empty());
    }

    #[test]
    fn test_open_property_an_unexecutable_claude_leaves_no_folder(
        number in NUMBERS,
    ) {
        let nodes = start_with_unexecutable_claude()?;

        let answer = ask_for_extra_login(&nodes, CLAUDE_CODE, number);

        let problem = answer.err().unwrap_or_default();
        prop_assert!(problem.starts_with(TERMINAL_PROBLEM), "{problem}");
        prop_assert_eq!(list_kept_names(&nodes)?, Vec::<String>::new());
    }

    #[test]
    fn test_read_claude_login_property_an_unexecutable_claude_is_unknown(
        read_count in 1_usize..4,
    ) {
        let nodes = start_with_unexecutable_claude()?;

        for _ in 0..read_count {
            let status = read_status(&nodes)?;
            prop_assert_eq!(&status[CLAUDE_LOGIN_FIELD], UNKNOWN_LOGIN);
        }
    }
}
