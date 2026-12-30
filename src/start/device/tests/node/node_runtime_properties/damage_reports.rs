use std::fs;

use proptest::prelude::*;
use serde_json::{Value, json};

use crate::support::node_leftover_properties::hosting_problem_steps::{
    forget_device_on, prepare_hosted_data, read_status_on,
};
use crate::support::node_runtime_properties::damaged_server_records::{
    KIND_FIELD, PROBLEM_FIELD, RECORD_DAMAGED_KIND, forget_device,
    read_status, set_up_again,
};
use crate::support::property_failure::fail;
use crate::support::server_hosting_backup_properties::runtime_steps::start_runtime;
use crate::support::test_device::TestDevice;
use crate::support::test_server::TestServer;

const ACCOUNT_FIELD: &str = "account";

#[derive(Debug)]
pub struct FreshSetUp {
    pub forgotten: Result<Value, String>,
    pub forgotten_status: Value,
    pub fresh_status: Value,
    _fresh_server: TestServer,
}

fn has_problem_text(status: &Value) -> bool {
    status[PROBLEM_FIELD]
        .as_str()
        .is_some_and(|problem| !problem.trim().is_empty())
}

pub fn check_damage_is_reported(status: &Value) -> Result<(), TestCaseError> {
    prop_assert_eq!(&status[KIND_FIELD], &json!(RECORD_DAMAGED_KIND));
    prop_assert!(has_problem_text(status), "{}", status);
    Ok(())
}

pub fn forget_and_set_up_again(
    device: &TestDevice,
) -> Result<FreshSetUp, TestCaseError> {
    let forgotten = forget_device(device);
    let forgotten_status = read_status(device).map_err(fail)?;
    let fresh_server = set_up_again(device).map_err(fail)?;
    let fresh_status = read_status(device).map_err(fail)?;
    Ok(FreshSetUp {
        forgotten,
        forgotten_status,
        fresh_status,
        _fresh_server: fresh_server,
    })
}

pub fn check_fresh_set_up(set_up: &FreshSetUp) -> Result<(), TestCaseError> {
    let forgotten_status = &set_up.forgotten_status;
    let fresh_status = &set_up.fresh_status;

    prop_assert_eq!(&set_up.forgotten, &Ok(Value::Null));
    prop_assert_eq!(&forgotten_status[PROBLEM_FIELD], &Value::Null);
    prop_assert_eq!(&forgotten_status[KIND_FIELD], &Value::Null);
    prop_assert_eq!(&forgotten_status[ACCOUNT_FIELD], &Value::Null);
    prop_assert!(fresh_status[ACCOUNT_FIELD].is_object(), "{}", fresh_status);
    prop_assert_eq!(&fresh_status[PROBLEM_FIELD], &Value::Null);
    Ok(())
}

pub fn check_hosting_computer_reports_damage(
    record_name: &str,
    damaged_bytes: &[u8],
) -> Result<(), TestCaseError> {
    let hosted = prepare_hosted_data().map_err(fail)?;
    let data_directory = hosted.data_directory.path();
    let record_path = data_directory.join(record_name);
    fs::write(record_path, damaged_bytes).map_err(fail)?;

    let runtime = start_runtime(data_directory, hosted.port).map_err(fail)?;
    let status = read_status_on(&runtime).map_err(fail)?;
    let forgotten = forget_device_on(&runtime);
    let forgotten_status = read_status_on(&runtime).map_err(fail)?;

    check_damage_is_reported(&status)?;
    prop_assert_eq!(forgotten, Ok(Value::Null));
    prop_assert_eq!(&forgotten_status[PROBLEM_FIELD], &Value::Null);
    prop_assert_eq!(&forgotten_status[ACCOUNT_FIELD], &Value::Null);
    Ok(())
}
