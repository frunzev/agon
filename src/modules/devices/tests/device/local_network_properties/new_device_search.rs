use proptest::test_runner::TestCaseError;

use crate::device::local_network_properties::counting_peer_server::CountingPeerServer;
use crate::device::local_network_properties::search_joining::{
    check_asked_at_most_once, count_asks_until_asked,
};
use crate::support::property_failure::fail;
use crate::support::test_device::TestDevice;

pub fn search_from_new_device(
    servers: &[&CountingPeerServer],
) -> Result<Vec<Vec<usize>>, String> {
    let joining = TestDevice::start()?;
    count_asks_until_asked(&joining, servers, &[])
}

pub fn check_new_device_asks_at_most_once(
    servers: &[&CountingPeerServer],
) -> Result<(), TestCaseError> {
    let counts = search_from_new_device(servers).map_err(fail)?;
    check_asked_at_most_once(&counts)
}
