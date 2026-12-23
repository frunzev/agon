use proptest::prelude::*;
use serde_json::Value;

use crate::agent_login_properties::login_steps::{
    CONTAINER_PLACE, finish_login, start_nodes,
};
use crate::login_secret_and_status_properties::login_records::{
    CLAUDE_LOGIN_FIELD, CREDENTIAL_KIND_FIELD, FAILED_STATE, UNKNOWN_LOGIN,
    read_status,
};
use crate::server_hosting_backup_properties::folder_locks::{
    OPEN_FOLDER_MODE, READ_ONLY_FOLDER_MODE, set_folder_mode,
};
use crate::support::login_runner::{
    ClaudePresence, LoginRunner, local_sandbox,
};
use crate::support::test_device::fail;

const UNKEPT_CASES: u32 = 1;
const LONG_CODE_PATTERN: &str = "[A-Za-z0-9_-]{20,40}";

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
        let problem = ending["problem"].as_str().unwrap_or_default();
        prop_assert_eq!(&ending["state"], FAILED_STATE);
        prop_assert!(!problem.is_empty(), "{ending}");
        prop_assert!(!problem.contains(&code), "{problem}");
        let status = read_status(&nodes)?;
        prop_assert_eq!(&status[CREDENTIAL_KIND_FIELD], &Value::Null);
    }

    #[test]
    fn test_read_claude_login_property_an_unexecutable_claude_is_unknown(
        read_count in 1_usize..4,
    ) {
        let presence = ClaudePresence::NotExecutable;
        let nodes = LoginRunner::start(&local_sandbox(), presence)
            .map_err(fail)?;

        for _ in 0..read_count {
            let status = read_status(&nodes)?;
            prop_assert_eq!(&status[CLAUDE_LOGIN_FIELD], UNKNOWN_LOGIN);
        }
    }
}
