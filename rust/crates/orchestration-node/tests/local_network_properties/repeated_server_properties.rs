use std::net::SocketAddr;

use proptest::prelude::*;

use crate::local_network_properties::announcing::Announcer;
use crate::local_network_properties::counting_peer_server::CountingPeerServer;
use crate::local_network_properties::new_device_search::check_new_device_asks_at_most_once;
use crate::local_network_properties::search_joining::{
    describe_with_direct_addresses, loopback_direct_addresses, search_cases,
};
use crate::support::test_device::fail;

const LOOPBACK_ADDRESS_COUNT: usize = 3;

fn address_order_strategy() -> impl Strategy<Value = Vec<usize>> {
    let positions: Vec<usize> = (0..LOOPBACK_ADDRESS_COUNT).collect();
    Just(positions).prop_shuffle()
}

fn arrange_addresses(
    server: &CountingPeerServer,
    order: &[usize],
) -> Result<Vec<SocketAddr>, TestCaseError> {
    let port = server.ipv4_port().map_err(fail)?;
    let direct_addresses = loopback_direct_addresses(port);
    let mut arranged = Vec::new();
    for position in order {
        arranged.push(direct_addresses[*position]);
    }
    Ok(arranged)
}

proptest! {
    #![proptest_config(search_cases())]

    #[test]
    fn test_describe_server_identity_property_more_addresses_ask_no_more(
        order in address_order_strategy(),
        first_count in 1..LOOPBACK_ADDRESS_COUNT,
    ) {
        let server = CountingPeerServer::start().map_err(fail)?;
        let port = server.ipv4_port().map_err(fail)?;
        let arranged = arrange_addresses(&server, &order)?;
        let mut announcer = Announcer::start().map_err(fail)?;
        for known_count in [first_count, LOOPBACK_ADDRESS_COUNT] {
            let known = &arranged[..known_count];
            let announced = describe_with_direct_addresses(&server, known);
            announcer
                .announce_server_address(&announced, port)
                .map_err(fail)?;
        }

        check_new_device_asks_at_most_once(&[&server])?;
    }
}
