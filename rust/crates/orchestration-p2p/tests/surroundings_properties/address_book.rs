use std::net::{IpAddr, Ipv4Addr, SocketAddr};

use orchestration_p2p::network::Network;
use orchestration_p2p::surroundings::Surroundings;
use proptest::prelude::*;

const HOME_FAMILY_START: u32 = 0xc0a8_0000;
const HOME_FAMILY_BITS: u32 = 0x0000_ffff;
const HOME_PREFIX_LENGTH: u8 = 24;
const HOST_BITS: u32 = 0xff;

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

pub fn at_home(networks: &[Network]) -> Surroundings {
    Surroundings {
        networks: networks.to_vec(),
    }
}

pub fn neighbour_of(network: Network, host: u32, port: u16) -> SocketAddr {
    let IpAddr::V4(own_ip) = network.own_ip else {
        return SocketAddr::new(network.own_ip, port);
    };
    let ip = (own_ip.to_bits() & !HOST_BITS) | (host & HOST_BITS);
    SocketAddr::from((Ipv4Addr::from(ip), port))
}
