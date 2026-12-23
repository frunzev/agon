use std::path::Path;

use orchestration_core::server_group::ServerGroup;
use orchestration_node::device_files::DeviceFiles;
use proptest::test_runner::TestCaseError;

use crate::support::test_device::{TestDevice, fail};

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
