use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::sync::Arc;
use std::time::Duration;

use orchestration_core::peer_address::PeerAddress;
use orchestration_node::link_point::LinkPoint;
use orchestration_node::node_error::NodeError;
use orchestration_node::server_address::ServerAddress;
use orchestration_node::server_client::{PeerDialer, ServerClient};
use orchestration_p2p::endpoint_keys::EndpointKeys;
use orchestration_p2p::endpoint_secret::EndpointSecret;
use orchestration_p2p::network::Network;
use orchestration_security::peer_address_check::DIRECT_ADDRESS_LIMIT;
use proptest::prelude::*;
use tokio::time::sleep;

use crate::local_network_properties::announcing::{
    Announcer, take_silent_port,
};
use crate::local_network_properties::counting_peer_server::CountingPeerServer;
use crate::local_network_properties::search_joining::{
    describe_with_direct_addresses, search_cases,
};
use crate::support::link_points::open_own_door;
use crate::support::peer_samples::any_secret;
use crate::support::runner_access::test_runtime;
use crate::support::server_access::use_peer_server;
use crate::support::test_device::{describe, fail};

const MOST_FALSE_PLACES: usize = DIRECT_ADDRESS_LIMIT + 4;
const MOST_OLD_ANNOUNCEMENTS: usize = 12;
const MOST_FAR_IPS: usize = 4;
const PAUSE_BEFORE_TRUE_NEWS: Duration = Duration::from_millis(2_500);
const FAR_NETWORK: [u8; 3] = [203, 0, 113];
const LONE_COMPUTER: Network = Network {
    own_ip: IpAddr::V4(Ipv4Addr::LOCALHOST),
    prefix_length: 32,
};

fn list_loopback_ips(count: usize) -> Vec<IpAddr> {
    let first_ip = u32::from(Ipv4Addr::LOCALHOST);
    let mut ips = Vec::new();
    for ip in (first_ip..).take(count) {
        ips.push(IpAddr::V4(Ipv4Addr::from(ip)));
    }
    ips
}

fn describe_keys(server: &PeerAddress) -> String {
    let address = ServerAddress::Peer(server.clone());
    address.without_places().to_string()
}

fn swap_door_key(server: &PeerAddress, stranger: &PeerAddress) -> PeerAddress {
    PeerAddress {
        endpoint_public_key: server.endpoint_public_key,
        ..stranger.clone()
    }
}

pub fn start_server_knowing(
    caller_secret: &EndpointSecret,
) -> Result<CountingPeerServer, TestCaseError> {
    let server = CountingPeerServer::start().map_err(fail)?;
    server.know_caller(caller_secret).map_err(fail)?;
    Ok(server)
}

pub fn locate_server_at(
    server: &CountingPeerServer,
    place: SocketAddr,
) -> PeerAddress {
    PeerAddress {
        direct_addresses: vec![place],
        ..server.peer_address()
    }
}

pub fn is_reached(answer: &Result<(), NodeError>) -> bool {
    matches!(answer, Err(NodeError::ServerRejected { .. }))
}

fn any_far_place() -> impl Strategy<Value = SocketAddr> {
    let [first, second, third] = FAR_NETWORK;
    (any::<u8>(), 1..=u16::MAX).prop_map(move |(number, port)| {
        SocketAddr::from(([first, second, third, number], port))
    })
}

async fn ask_from_a_lone_computer(
    caller_secret: &EndpointSecret,
    server: &PeerAddress,
) -> Result<Result<(), NodeError>, String> {
    let front_door = open_own_door().map_err(describe)?;
    let _has_moved = front_door.set_networks(vec![LONE_COMPUTER]);
    let caller =
        LinkPoint::open(&front_door, caller_secret).map_err(describe)?;
    let caller = Arc::new(caller);
    let dialer = Arc::new(PeerDialer::default());
    dialer.call_from(&caller);
    let address = ServerAddress::Peer(server.clone());
    let client = ServerClient::connect(&address, &dialer).map_err(describe)?;

    let answer = client.check_health().await;
    caller.close().await;
    Ok(answer)
}

proptest! {
    #![proptest_config(search_cases())]

    #[test]
    fn test_find_moved_server_property_a_false_announcement_cuts_nobody_off(
        caller_secret in any_secret(),
        stranger_secret in any_secret(),
        false_place_count in 1..=MOST_FALSE_PLACES,
    ) {
        let server = CountingPeerServer::start().map_err(fail)?;
        let server_address = server.peer_address();
        let stranger_keys = EndpointKeys::from_secret(&stranger_secret);
        let stranger_address = stranger_keys.address_at(Vec::new());
        let falsified = swap_door_key(&server_address, &stranger_address);
        let silent_socket = take_silent_port().map_err(fail)?;
        let false_port = silent_socket.local_addr().map_err(fail)?.port();
        let mut stranger = Announcer::start().map_err(fail)?;
        for announced in [&falsified, &server_address] {
            for place_count in [false_place_count, MOST_FALSE_PLACES] {
                let false_ips = list_loopback_ips(place_count);
                let false_text = describe_keys(announced);
                stranger
                    .announce_server_at(&false_ips, &false_text, false_port)
                    .map_err(fail)?;
            }
        }

        let (while_silent, afterwards) =
            use_peer_server(&caller_secret, &server_address, async |client| {
                let while_silent = client.check_health().await;
                let is_known = server.know_caller(&caller_secret);
                is_known.map_err(NodeError::ServerUnreachable)?;
                Ok((while_silent, client.check_health().await))
            })
            .map_err(fail)?;

        let is_unreachable =
            matches!(while_silent, Err(NodeError::ServerUnreachable(_)));
        prop_assert!(is_unreachable, "{:?}", while_silent);
        prop_assert!(is_reached(&afterwards), "{:?}", afterwards);
        prop_assert_eq!(server.count_requests(), 1);
    }

    #[test]
    fn test_find_moved_peer_property_other_news_hide_no_new_place(
        caller_secret in any_secret(),
        old_announcement_count in 6..=MOST_OLD_ANNOUNCEMENTS,
    ) {
        let server = start_server_knowing(&caller_secret)?;
        let stranger = start_server_knowing(&caller_secret)?;
        let silent_socket = take_silent_port().map_err(fail)?;
        let old_place = silent_socket.local_addr().map_err(fail)?;
        let known_address = locate_server_at(&server, old_place);
        let falsified =
            swap_door_key(&known_address, &stranger.peer_address());
        let mut network = Announcer::start().map_err(fail)?;
        for _ in 0..old_announcement_count {
            for (announced, port) in [
                (&known_address, old_place.port()),
                (&falsified, server.port()),
            ] {
                network
                    .announce_server_address(&describe_keys(announced), port)
                    .map_err(fail)?;
            }
        }
        network
            .announce_server_address(
                &describe_keys(&falsified),
                stranger.port(),
            )
            .map_err(fail)?;
        let true_text = describe_keys(&server.peer_address());
        network
            .announce_server_address(&true_text, server.port())
            .map_err(fail)?;

        let answer =
            use_peer_server(&caller_secret, &known_address, async |client| {
                Ok(client.check_health().await)
            })
            .map_err(fail)?;

        prop_assert!(is_reached(&answer), "{:?}", answer);
        prop_assert_eq!(server.count_requests(), 1);
        prop_assert_eq!(stranger.count_connections(), 0);
    }

    #[test]
    fn test_keep_near_places_property_a_far_place_is_never_offered(
        caller_secret in any_secret(),
        far_place in any_far_place(),
        far_ip_count in 1..=MOST_FAR_IPS,
    ) {
        let server = start_server_knowing(&caller_secret)?;
        let silent_socket = take_silent_port().map_err(fail)?;
        let old_place = silent_socket.local_addr().map_err(fail)?;
        let known_address = locate_server_at(&server, old_place);
        let far_text = describe_with_direct_addresses(&server, &[far_place]);
        let loopback_ips = list_loopback_ips(far_ip_count + 1);
        let (own_ip, far_ips) = loopback_ips.split_at(1);
        let mut stranger = Announcer::start().map_err(fail)?;
        for (ips, port) in
            [(own_ip, old_place.port()), (far_ips, server.port())]
        {
            stranger
                .announce_server_at(ips, &far_text, port)
                .map_err(fail)?;
        }

        let runtime = test_runtime().map_err(fail)?;
        let (announced, answer) = runtime.block_on(async {
            let announcing = async {
                sleep(PAUSE_BEFORE_TRUE_NEWS).await;
                let true_text = describe_keys(&known_address);
                stranger.announce_server_address(&true_text, server.port())
            };
            let asking =
                ask_from_a_lone_computer(&caller_secret, &known_address);
            tokio::join!(announcing, asking)
        });
        announced.map_err(fail)?;
        let answer = answer.map_err(fail)?;

        prop_assert!(is_reached(&answer), "{:?}", answer);
        prop_assert_eq!(server.count_requests(), 1);
    }
}
