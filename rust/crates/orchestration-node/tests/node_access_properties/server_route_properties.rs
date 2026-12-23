use std::sync::Arc;

use orchestration_node::node_error::NodeError;
use orchestration_node::server_address::ServerAddress;
use orchestration_node::server_client::{PeerDialer, ServerClient};
use orchestration_p2p::peer_configuration::RelayChoice;
use proptest::prelude::*;

use crate::support::address_strategies::{
    peer_address_strategy, server_address_strategy,
};
use crate::support::runner_access::test_runtime;
use crate::support::test_device::fail;
use crate::support::test_server::TestServer;

const ROUTE_CASES: u32 = 8;
const UNUSABLE_RELAY_PATTERN: &str = "[a-z]{1,8} [a-z]{1,8}";

proptest! {
    #![proptest_config(ProptestConfig::with_cases(ROUTE_CASES))]

    #[test]
    fn test_connect_in_order_property_no_address_means_no_server(
        address in server_address_strategy(),
    ) {
        let dialer = Arc::new(PeerDialer::new(RelayChoice::Disabled));

        let connected = ServerClient::connect_in_order(&address, &[], &dialer);

        let has_no_server = matches!(connected, Err(NodeError::NoAppServer));
        prop_assert!(has_no_server, "{:?}", connected);
    }

    #[test]
    fn test_deliver_property_an_own_problem_does_not_try_the_next_server(
        peer_address in peer_address_strategy(),
        unusable_relay in UNUSABLE_RELAY_PATTERN,
    ) {
        let server = TestServer::start().map_err(fail)?;
        let next_address =
            ServerAddress::parse(&server.address).map_err(fail)?;
        let first_address = ServerAddress::Peer(peer_address);
        let ordered = [first_address.clone(), next_address];
        let relay = RelayChoice::Custom(unusable_relay);
        let dialer = Arc::new(PeerDialer::new(relay));
        let client =
            ServerClient::connect_in_order(&first_address, &ordered, &dialer)
                .map_err(fail)?;

        let runtime = test_runtime().map_err(fail)?;
        let checked = runtime.block_on(client.check_health());

        let is_own_problem = matches!(checked, Err(NodeError::PeerLink(_)));
        prop_assert!(is_own_problem, "{:?}", checked);
        prop_assert!(server.recorded_requests().is_empty());
    }
}
