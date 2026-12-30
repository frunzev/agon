use agon_modules::devices::{AppServerRecord, Node, NodeError, ServerAddress};
use proptest::test_runner::TestCaseError;
use tempfile::TempDir;

use crate::support::bare_node::configure_bare_node;
use crate::support::property_failure::fail;

pub const ACCESS_CASES: u32 = 2;

pub fn open_node(data_directory: &TempDir) -> Result<Node, NodeError> {
    let configuration = configure_bare_node(data_directory.path());
    Node::open_on_hardware(&configuration, None)
}

pub fn remember_address(
    node: &Node,
    address: &ServerAddress,
) -> Result<(), TestCaseError> {
    let server = node.connect_to_server(address).map_err(fail)?;
    node.remember_app_server(&server).map_err(fail)
}

pub fn read_app_server_address(
    node: &Node,
) -> Result<ServerAddress, NodeError> {
    let server = node.app_server()?;
    Ok(server.address().clone())
}

pub fn save_record(
    node: &Node,
    server_address: &str,
) -> Result<(), TestCaseError> {
    let record = AppServerRecord {
        server_address: server_address.to_owned(),
    };
    node.device_files().save_app_server(&record).map_err(fail)
}

pub fn has_no_app_server(node: &Node) -> bool {
    matches!(node.app_server(), Err(NodeError::NoAppServer))
}
