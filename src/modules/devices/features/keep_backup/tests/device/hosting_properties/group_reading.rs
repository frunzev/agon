use std::path::Path;

use agon_modules::devices::{DeviceFiles, ServerGroup};
use proptest::test_runner::TestCaseError;

use crate::support::property_failure::fail;
use crate::support::test_device::TestDevice;

pub fn load_saved_group(
    device: &TestDevice,
) -> Result<ServerGroup, TestCaseError> {
    load_group_saved_in(device.data_directory.path())
}

pub fn load_group_saved_in(
    data_directory: &Path,
) -> Result<ServerGroup, TestCaseError> {
    let files = DeviceFiles::open(data_directory).map_err(fail)?;
    let saved = files.load_server_group().map_err(fail)?;
    saved.ok_or_else(|| fail("the device saved no server group"))
}

pub fn list_server_ids(group: &ServerGroup) -> Vec<String> {
    let mut server_ids: Vec<String> = Vec::new();
    for member in &group.members {
        server_ids.push(member.membership.server_id.0.clone());
    }
    server_ids.sort();
    server_ids
}
