use orchestration_core::identifiers::DeviceId;
use orchestration_core::local_folders::{LocalFolder, render_local_address};
use proptest::prelude::*;

pub fn local_address(
    device_id: &DeviceId,
    path: &str,
) -> Result<String, TestCaseError> {
    let folder = LocalFolder {
        device_id: device_id.clone(),
        path: path.to_owned(),
    };
    render_local_address(&folder)
        .map_err(|problem| TestCaseError::fail(problem.to_string()))
}
