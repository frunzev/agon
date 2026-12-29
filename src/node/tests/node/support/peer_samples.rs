use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};

use orchestration_core::peer_address::PeerAddress;
use orchestration_p2p::endpoint_keys::EndpointKeys;
use orchestration_p2p::endpoint_secret::EndpointSecret;
use proptest::prelude::*;

const LONGEST_PLACE_LIST: usize = 5;

pub fn any_secret() -> impl Strategy<Value = EndpointSecret> {
    any::<[u8; 32]>().prop_map(EndpointSecret::new)
}

pub fn any_place() -> impl Strategy<Value = SocketAddr> {
    prop_oneof![
        (any::<[u8; 4]>(), 1..u16::MAX).prop_map(|(octets, port)| {
            SocketAddr::new(IpAddr::V4(Ipv4Addr::from(octets)), port)
        }),
        (any::<[u8; 16]>(), 1..u16::MAX).prop_map(|(octets, port)| {
            SocketAddr::new(IpAddr::V6(Ipv6Addr::from(octets)), port)
        }),
    ]
}

pub fn any_places() -> impl Strategy<Value = Vec<SocketAddr>> {
    prop::collection::vec(any_place(), 0..LONGEST_PLACE_LIST)
}

pub fn any_peer_address() -> impl Strategy<Value = PeerAddress> {
    (any_secret(), any_places()).prop_map(|(secret, places)| {
        EndpointKeys::from_secret(&secret).address_at(places)
    })
}
