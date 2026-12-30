use proptest::prelude::*;
use serde_json::Value;

use crate::keep_backup::device::server_hosting_backup_properties::backup_fixtures::STEADY_TAKEOVER_SECONDS;
use crate::support::free_port::pick_free_port;
use crate::support::property_failure::fail;
use crate::support::test_device::TestDevice;

pub const NO_ACCOUNT_REFUSAL: &str = "this device has no account yet";

pub struct KeepingDevice {
    pub port: u16,
    pub device: TestDevice,
}

pub fn start_keeping_device() -> Result<KeepingDevice, TestCaseError> {
    let port = pick_free_port().map_err(fail)?;
    let device = TestDevice::start_keeping(port, STEADY_TAKEOVER_SECONDS)
        .map_err(fail)?;
    Ok(KeepingDevice { port, device })
}

pub fn check_always_refused(
    attempt_count: usize,
    expected_refusal: &str,
    attempt: impl Fn() -> Result<Value, String>,
) -> Result<(), TestCaseError> {
    for _ in 0..attempt_count {
        let refused = attempt();
        prop_assert_eq!(refused, Err(expected_refusal.to_owned()));
    }
    Ok(())
}
