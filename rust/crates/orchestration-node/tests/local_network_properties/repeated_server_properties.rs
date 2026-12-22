use std::net::SocketAddr;

use proptest::prelude::*;

use crate::local_network_properties::announcing::Announcer;
use crate::local_network_properties::counting_peer_server::CountingPeerServer;
use crate::local_network_properties::new_device_search::{
    check_new_device_asks_at_most_once, start_servers,
};
use crate::local_network_properties::search_joining::{
    describe_with_direct_addresses, loopback_direct_addresses, search_cases,
};
use crate::support::test_device::fail;

const LOOPBACK_ADDRESS_COUNT: usize = 3;
const SERVER_COUNT: usize = 2;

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

fn announce_in_both_orders(
    announcer: &mut Announcer,
    server: &CountingPeerServer,
    order: &[usize],
) -> Result<(), TestCaseError> {
    let port = server.ipv4_port().map_err(fail)?;
    let arranged = arrange_addresses(server, order)?;
    let mut reversed = arranged.clone();
    reversed.reverse();
    for addresses in [arranged, reversed] {
        let ordered_address =
            describe_with_direct_addresses(server, &addresses);
        announcer
            .announce_server_address(&ordered_address, port)
            .map_err(fail)?;
    }
    Ok(())
}

proptest! {
    #![proptest_config(search_cases())]

    #[test]
    fn test_describe_server_identity_property_reordered_addresses_ask_once(
        order in address_order_strategy(),
    ) {
        let server = CountingPeerServer::start().map_err(fail)?;
        let mut announcer = Announcer::start().map_err(fail)?;
        announce_in_both_orders(&mut announcer, &server, &order)?;

        check_new_device_asks_at_most_once(&[&server])?;
    }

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

    #[test]
    fn test_describe_server_identity_property_each_server_is_asked_once(
        order in address_order_strategy(),
    ) {
        let servers = start_servers(SERVER_COUNT)?;
        let mut announcer = Announcer::start().map_err(fail)?;
        for server in &servers {
            announce_in_both_orders(&mut announcer, server, &order)?;
        }
        let server_references: Vec<&CountingPeerServer> =
            servers.iter().collect();

        check_new_device_asks_at_most_once(&server_references)?;
    }
}
