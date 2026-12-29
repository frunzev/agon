use orchestration_node::node::Node;
use orchestration_node::server_address::ServerAddress;
use proptest::test_runner::TestCaseError;
use tempfile::TempDir;

use crate::node_access_properties::access_node::{
    open_node, remember_address,
};
use crate::support::test_device::fail;

pub fn open_node_in_new_folder() -> Result<(TempDir, Node), TestCaseError> {
    let data_directory = TempDir::new().map_err(fail)?;
    let node = open_node(&data_directory).map_err(fail)?;
    Ok((data_directory, node))
}

pub fn remember_every_address(
    node: &Node,
    addresses: &[ServerAddress],
) -> Result<(), TestCaseError> {
    for address in addresses {
        remember_address(node, address)?;
    }
    Ok(())
}
