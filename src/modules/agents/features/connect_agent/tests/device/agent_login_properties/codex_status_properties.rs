use std::env;
use std::fs;
use std::process::Command;

use agon_modules::agents::{
    AgentEnvironment, AgentKind, AgentLoginState, list_key_variables,
    read_login_state,
};
use proptest::test_runner::TestCaseError;
use tempfile::TempDir;

use crate::support::agent_login_properties::login_steps::{
    CLAUDE_LOGIN_FIELD, read_status_field, start_nodes,
};
use crate::support::error_description::describe;
use crate::support::login_runner::{LOGIN_FIXTURES, SYSTEM_SEARCH_PATH};
use crate::support::property_failure::fail;
use crate::support::test_rerun::{is_rerun, rerun_alone};

const KEY_TEST_NAME: &str = concat!(
    "connect_agent::device::agent_login_properties::",
    "codex_status_properties::",
    "test_read_login_state_property_a_codex_key_counts_as_logged_in",
);
const HOME_TEST_NAME: &str = concat!(
    "connect_agent::device::agent_login_properties::",
    "codex_status_properties::",
    "test_read_login_state_property_an_unasked_codex_reads_unknown",
);
const SEARCH_PATH_VARIABLE: &str = "PATH";
const HOME_VARIABLE: &str = "HOME";
const MISSING_HOME_NAMES: [&str; 2] = ["missing-home", "missing/home"];
const KEY_TEXTS: [&str; 2] = ["codex-key", "a key with spaces"];
const HELD_STATUS_FILE_NAME: &str = "held-status";
const CODEX_LOGIN_FIELD: &str = "codex_login";
const NOT_LOGGED_IN_NAME: &str = "not_logged_in";
const UNKNOWN_NAME: &str = "unknown";

fn rerun_with_codex(
    test_name: &str,
    variable: &str,
    text: &str,
) -> Result<String, String> {
    let mut test_program = Command::new(env::current_exe().map_err(describe)?);
    test_program
        .env(
            SEARCH_PATH_VARIABLE,
            format!("{LOGIN_FIXTURES}:{SYSTEM_SEARCH_PATH}"),
        )
        .env(variable, text);
    rerun_alone(test_program, test_name)
}

#[test]
fn test_read_login_state_property_a_codex_key_counts_as_logged_in() {
    if is_rerun() {
        let environment = AgentEnvironment::new();
        let state = read_login_state(AgentKind::Codex, &environment);
        assert_eq!(state, AgentLoginState::LoggedIn);
        return;
    }

    for variable in list_key_variables(AgentKind::Codex) {
        for key in KEY_TEXTS {
            let rerun = rerun_with_codex(KEY_TEST_NAME, variable, key);
            assert!(rerun.is_ok(), "{variable} {key}: {rerun:?}");
        }
    }
}

#[test]
fn test_read_login_state_property_an_unasked_codex_reads_unknown()
-> Result<(), String> {
    if is_rerun() {
        let environment = AgentEnvironment::new();
        let state = read_login_state(AgentKind::Codex, &environment);
        assert_eq!(state, AgentLoginState::Unknown);
        return Ok(());
    }

    let folder = TempDir::new().map_err(describe)?;
    for home_name in MISSING_HOME_NAMES {
        let home = folder.path().join(home_name).display().to_string();
        rerun_with_codex(HOME_TEST_NAME, HOME_VARIABLE, &home)?;
    }
    Ok(())
}

#[test]
fn test_check_again_property_a_silent_codex_is_unknown_and_hides_no_other()
-> Result<(), TestCaseError> {
    let nodes = start_nodes()?;
    let held_status = nodes.records.path().join(HELD_STATUS_FILE_NAME);

    fs::write(&held_status, "").map_err(fail)?;
    let silent = nodes.read_login_status().map_err(fail)?;
    fs::remove_file(&held_status).map_err(fail)?;
    let answered = read_status_field(&nodes, CODEX_LOGIN_FIELD)?;

    assert_eq!(silent[CODEX_LOGIN_FIELD], UNKNOWN_NAME);
    assert_eq!(silent[CLAUDE_LOGIN_FIELD], NOT_LOGGED_IN_NAME);
    assert_eq!(answered, NOT_LOGGED_IN_NAME);
    Ok(())
}
