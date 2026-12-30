use proptest::test_runner::TestCaseError;
use serde_json::Value;

use crate::support::node_leftover_properties::hosting_problem_steps::{
    FailedHosting, HostingFailure, forget_device_on, read_status_on,
    start_after_failure,
};
use crate::support::property_failure::fail;

pub struct FailedHostingStatus {
    pub failed: FailedHosting,
    pub status: Value,
}

pub struct ForgottenHosting {
    pub failed: FailedHosting,
    pub forgotten: Result<Value, String>,
    pub status: Value,
}

pub fn read_status_after_failure(
    failure: &HostingFailure,
) -> Result<FailedHostingStatus, TestCaseError> {
    let failed = start_after_failure(failure).map_err(fail)?;
    let status = read_status_on(&failed.runtime).map_err(fail)?;
    Ok(FailedHostingStatus { failed, status })
}

pub fn forget_after_failure(
    failure: &HostingFailure,
) -> Result<ForgottenHosting, TestCaseError> {
    let failed = start_after_failure(failure).map_err(fail)?;
    let forgotten = forget_device_on(&failed.runtime);
    let status = read_status_on(&failed.runtime).map_err(fail)?;
    Ok(ForgottenHosting {
        failed,
        forgotten,
        status,
    })
}
