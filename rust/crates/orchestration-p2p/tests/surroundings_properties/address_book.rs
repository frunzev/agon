use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};

use orchestration_p2p::network::Network;
use orchestration_p2p::surroundings::{NetworkReach, Surroundings};
use proptest::prelude::*;

const HOME_FAMILY_START: u32 = 0xc0a8_0000;
const HOME_FAMILY_BITS: u32 = 0x0000_ffff;
const INTERNET_START: u128 = 0x2600 << 112;
const INTERNET_BITS: u128 = u128::MAX >> 8;
const HOME_PREFIX_LENGTH: u8 = 24;
const HOST_BITS: u32 = 0xff;

const CLOSED_OLDER_RANGES: [(u32, u32); 14] = [
    (0x0000_0000, 8),
    (0x0a00_0000, 8),
    (0x6440_0000, 10),
    (0x7f00_0000, 8),
    (0xa9fe_0000, 16),
    (0xac10_0000, 12),
    (0xc000_0000, 24),
    (0xc000_0200, 24),
    (0xc0a8_0000, 16),
    (0xc612_0000, 15),
    (0xc633_6400, 24),
    (0xcb00_7100, 24),
    (0xe000_0000, 4),
    (0xf000_0000, 4),
];

const CLOSED_RANGES: [(u128, u32); 10] = [
    (0x2001 << 112, 23),
    (0x2002 << 112, 16),
    (0x3fff << 112, 20),
    (0, 8),
    (0x0100 << 112, 8),
    (0x2001_0db8 << 96, 32),
    (0x4000 << 112, 2),
    (0xfc00 << 112, 7),
    (0xfe80 << 112, 10),
    (0xff00 << 112, 8),
];

pub fn any_reach() -> impl Strategy<Value = NetworkReach> {
    prop_oneof![
        Just(NetworkReach::SameNetworkOnly),
        Just(NetworkReach::AnyNetwork),
    ]
}

pub fn any_network() -> impl Strategy<Value = Network> {
    any::<IpAddr>().prop_flat_map(|own_ip| {
        let longest_prefix: u8 = if own_ip.is_ipv4() { 32 } else { 128 };
        (0..=longest_prefix).prop_map(move |prefix_length| Network {
            own_ip,
            prefix_length,
        })
    })
}

prop_compose! {
    pub fn home_network()(bits in any::<u32>()) -> Network {
        let own_ip = HOME_FAMILY_START | (bits & HOME_FAMILY_BITS);
        Network {
            own_ip: IpAddr::from(Ipv4Addr::from(own_ip)),
            prefix_length: HOME_PREFIX_LENGTH,
        }
    }
}

pub fn at_home(networks: &[Network], reach: NetworkReach) -> Surroundings {
    Surroundings {
        networks: networks.to_vec(),
        reach,
    }
}

pub fn neighbour_of(network: Network, host: u32, port: u16) -> SocketAddr {
    let IpAddr::V4(own_ip) = network.own_ip else {
        return SocketAddr::new(network.own_ip, port);
    };
    let ip = (own_ip.to_bits() & !HOST_BITS) | (host & HOST_BITS);
    SocketAddr::from((Ipv4Addr::from(ip), port))
}

pub fn internet_place() -> impl Strategy<Value = SocketAddr> {
    let older = (11_u8..=99, any::<[u8; 3]>()).prop_map(|(first, rest)| {
        IpAddr::from([first, rest[0], rest[1], rest[2]])
    });
    let newer = any::<u128>().prop_map(|bits| {
        IpAddr::from(Ipv6Addr::from(INTERNET_START | (bits & INTERNET_BITS)))
    });
    (prop_oneof![older, newer], 1_u16..).prop_map(SocketAddr::from)
}

pub fn closed_place() -> impl Strategy<Value = SocketAddr> {
    let older = (prop::sample::select(&CLOSED_OLDER_RANGES[..]), any::<u32>())
        .prop_map(|((start, length), bits)| {
            IpAddr::from(Ipv4Addr::from(start | (bits & (u32::MAX >> length))))
        });
    let newer = (prop::sample::select(&CLOSED_RANGES[..]), any::<u128>())
        .prop_map(|((start, length), bits)| {
            let ip = start | (bits & (u128::MAX >> length));
            IpAddr::from(Ipv6Addr::from(ip))
        })
        .prop_filter("an IPv4 address in disguise", |ip| {
            ip.to_canonical().is_ipv6()
        });
    (prop_oneof![older, newer], any::<u16>()).prop_map(SocketAddr::from)
}

pub fn place_without_port() -> impl Strategy<Value = SocketAddr> {
    internet_place().prop_map(|place| SocketAddr::new(place.ip(), 0))
}
