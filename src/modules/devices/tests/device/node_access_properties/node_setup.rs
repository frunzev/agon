use agon_modules::devices::{Node, ServerAddress};
use proptest::test_runner::TestCaseError;
use tempfile::TempDir;

use crate::support::node_access_properties::access_node::{
    open_node, remember_address,
};
use crate::support::property_failure::fail;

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
