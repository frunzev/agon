use std::fs;
use std::ops::Range;
use std::path::PathBuf;

use proptest::test_runner::TestCaseError;
use serde_json::{Value, json};

use crate::support::agent_login_properties::login_steps::{
    LOCAL_PLACE, LOGIN_PROMPT, enter_login_code, read_status_field,
};
use crate::support::login_runner::LoginRunner;
use crate::support::property_failure::fail;

pub const CODEX: &str = "codex";
pub const NUMBERS: Range<u32> = 2..50;
const EXTRA_LOGINS_FIELD: &str = "extra_logins";
const SUBSCRIPTIONS_FOLDER: &str = "agent-subscriptions";

pub fn ask_for_extra_login(
    nodes: &LoginRunner,
    agent: &str,
    number: u32,
) -> Result<Value, String> {
    nodes.run(&json!({
        "command": "start_agent_login",
        "agent": agent,
        "subscription": number,
        "place": LOCAL_PLACE
    }))
}

pub fn start_extra_login(
    nodes: &LoginRunner,
    number: u32,
) -> Result<(), TestCaseError> {
    ask_for_extra_login(nodes, CODEX, number).map_err(fail)?;
    nodes.wait_for_login_text(LOGIN_PROMPT).map_err(fail)
}

pub fn finish_extra_login(
    nodes: &LoginRunner,
    number: u32,
    code: &str,
) -> Result<Value, TestCaseError> {
    start_extra_login(nodes, number)?;
    enter_login_code(nodes, code)
}

pub fn remove_extra_login(
    nodes: &LoginRunner,
    number: u32,
) -> Result<Value, String> {
    nodes.run(&json!({
        "command": "remove_agent_subscription",
        "agent": CODEX,
        "subscription": number,
        "place": LOCAL_PLACE
    }))
}

pub fn list_extra_numbers(
    nodes: &LoginRunner,
) -> Result<Vec<u64>, TestCaseError> {
    let extra_logins = read_status_field(nodes, EXTRA_LOGINS_FIELD)?;
    let mut numbers = Vec::new();
    for extra in extra_logins.as_array().into_iter().flatten() {
        numbers.extend(extra["subscription"].as_u64());
    }
    Ok(numbers)
}

pub fn locate_subscriptions(nodes: &LoginRunner) -> PathBuf {
    nodes.data.path().join(SUBSCRIPTIONS_FOLDER)
}

pub fn list_kept_names(
    nodes: &LoginRunner,
) -> Result<Vec<String>, TestCaseError> {
    let subscriptions = locate_subscriptions(nodes);
    if !subscriptions.exists() {
        return Ok(Vec::new());
    }
    let mut names = Vec::new();
    for entry in fs::read_dir(subscriptions).map_err(fail)? {
        let name = entry.map_err(fail)?.file_name();
        names.push(name.to_string_lossy().into_owned());
    }
    Ok(names)
}
