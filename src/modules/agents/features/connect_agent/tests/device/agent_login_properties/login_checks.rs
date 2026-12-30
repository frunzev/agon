use std::fs;

use proptest::prelude::*;

use crate::support::agent_login_properties::login_steps::{
    RUNNING_STATE, TYPED_CODE_FILE_NAME, read_login, start_login, stop_login,
};
use crate::support::login_runner::LoginRunner;
use crate::support::property_failure::fail;

pub fn check_next_login_runs(
    nodes: &LoginRunner,
    next_place: &str,
) -> Result<(), TestCaseError> {
    start_login(nodes, next_place).map_err(fail)?;

    let shown = read_login(nodes).map_err(fail)?;
    prop_assert_eq!(&shown["place"], next_place);
    prop_assert_eq!(&shown["state"], RUNNING_STATE);
    stop_login(nodes).map_err(fail)?;
    Ok(())
}

pub fn check_typed_code_arrived(
    nodes: &LoginRunner,
    code: &str,
) -> Result<(), TestCaseError> {
    let typed_path = nodes.records.path().join(TYPED_CODE_FILE_NAME);
    let typed = fs::read_to_string(typed_path).map_err(fail)?;

    prop_assert_eq!(typed.trim_end(), code);
    Ok(())
}
