use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

use if_addrs::{IfAddr, IfOperStatus, Ifv4Addr, Ifv6Addr, Interface};
use orchestration_p2p::network::Network;
use orchestration_p2p::network_watch::describe_networks;
use proptest::prelude::*;

const OLDER_WIDTH: u8 = 32;
const NEWER_WIDTH: u8 = 128;
const WIDEST_OLDER_PREFIX: u8 = 8;
const WIDEST_NEWER_PREFIX: u8 = 48;
const LINK_LOCAL_START: u128 = 0xfe80 << 112;
const LINK_LOCAL_BITS: u128 = u64::MAX as u128;

fn network_card(ip: IpAddr, prefixlen: u8) -> Interface {
    let addr = match ip {
        IpAddr::V4(ip) => IfAddr::V4(Ifv4Addr {
            ip,
            netmask: Ipv4Addr::UNSPECIFIED,
            prefixlen,
            broadcast: None,
        }),
        IpAddr::V6(ip) => IfAddr::V6(Ifv6Addr {
            ip,
            netmask: Ipv6Addr::UNSPECIFIED,
            prefixlen,
            broadcast: None,
        }),
    };
    Interface {
        name: String::from("made-up"),
        addr,
        index: None,
        oper_status: IfOperStatus::Up,
        is_p2p: false,
    }
}

fn is_only_this_device(network: Network) -> bool {
    let width = if network.own_ip.is_ipv4() {
        OLDER_WIDTH
    } else {
        NEWER_WIDTH
    };
    network.prefix_length == width
}

fn usable_ip() -> impl Strategy<Value = IpAddr> {
    let older = (11_u8..=99, any::<[u8; 3]>()).prop_map(|(first, rest)| {
        IpAddr::from([first, rest[0], rest[1], rest[2]])
    });
    let newer = any::<[u8; 15]>().prop_map(|rest| {
        let mut octets = [0x26; 16];
        octets[1..].copy_from_slice(&rest);
        IpAddr::from(octets)
    });
    prop_oneof![older, newer]
}

proptest! {
    #[test]
    fn test_describe_networks_property_a_real_network_keeps_its_size(
        ip in usable_ip(),
        size in any::<prop::sample::Index>(),
    ) {
        let (widest, width) = if ip.is_ipv4() {
            (WIDEST_OLDER_PREFIX, OLDER_WIDTH)
        } else {
            (WIDEST_NEWER_PREFIX, NEWER_WIDTH)
        };
        let steps = usize::from(width - widest) + 1;
        let prefix_length = width - u8::try_from(size.index(steps))?;

        let networks = describe_networks(&[network_card(ip, prefix_length)]);

        prop_assert_eq!(networks, vec![Network { own_ip: ip, prefix_length }]);
    }

    #[test]
    fn test_describe_networks_property_an_unbelievably_wide_one_is_not_shared(
        ip in usable_ip(),
        size in any::<prop::sample::Index>(),
    ) {
        let widest = if ip.is_ipv4() {
            WIDEST_OLDER_PREFIX
        } else {
            WIDEST_NEWER_PREFIX
        };
        let prefix_length = u8::try_from(size.index(usize::from(widest)))?;

        let networks = describe_networks(&[network_card(ip, prefix_length)]);

        prop_assert!(networks.iter().all(|network| network.own_ip == ip));
        prop_assert!(networks.into_iter().all(is_only_this_device));
    }

    #[test]
    fn test_describe_networks_property_a_tunnel_is_not_a_shared_network(
        ip in usable_ip(),
        prefix_length in 0..=OLDER_WIDTH,
    ) {
        let mut tunnel = network_card(ip, prefix_length);
        tunnel.is_p2p = true;

        let networks = describe_networks(&[tunnel]);

        prop_assert_eq!(networks.len(), 1);
        prop_assert!(networks.into_iter().all(is_only_this_device));
    }

    #[test]
    fn test_describe_networks_property_useless_cards_are_left_out(
        ip in usable_ip(),
        loopback in any::<[u8; 3]>(),
        link_local in any::<u128>(),
        prefix_length in 0..=OLDER_WIDTH,
    ) {
        let [second, third, fourth] = loopback;
        let own_older = Ipv4Addr::new(127, second, third, fourth);
        let link_local =
            Ipv6Addr::from(LINK_LOCAL_START | (link_local & LINK_LOCAL_BITS));
        let mut unplugged = network_card(ip, prefix_length);
        unplugged.oper_status = IfOperStatus::Down;
        let cards = [
            network_card(own_older.into(), prefix_length),
            network_card(Ipv6Addr::LOCALHOST.into(), prefix_length),
            network_card(link_local.into(), prefix_length),
            unplugged,
        ];

        prop_assert_eq!(describe_networks(&cards), Vec::new());
    }
}
