use std::fs;

use crate::node_leftover_properties::hosting_problem_steps::{
    HostedData, prepare_hosted_data,
};
use crate::support::test_device::describe;

const GROUP_FILE_NAME: &str = "server-group.json";

pub fn prepare_hosted_data_without_group() -> Result<HostedData, String> {
    let hosted = prepare_hosted_data()?;
    let group_path = hosted.data_directory.path().join(GROUP_FILE_NAME);
    fs::remove_file(group_path).map_err(describe)?;
    Ok(hosted)
}
