use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr, SocketAddrV6};

use orchestration_core::device::RunnerLink;
use orchestration_p2p::network::{Network, write_plainly};
use orchestration_p2p::surroundings::NetworkReach;
use proptest::prelude::*;

use crate::address_book::{any_network, any_reach, at_home};

fn flip_bit(ip: IpAddr, position: u8) -> IpAddr {
    match ip {
        IpAddr::V4(ip) => {
            let bit = 1 << (31 - position % 32);
            IpAddr::from(Ipv4Addr::from(ip.to_bits() ^ bit))
        }
        IpAddr::V6(ip) => {
            let bit = 1 << (127 - position % 128);
            IpAddr::from(Ipv6Addr::from(ip.to_bits() ^ bit))
        }
    }
}

fn width_of(ip: IpAddr) -> u8 {
    if ip.is_ipv4() { 32 } else { 128 }
}

proptest! {
    #[test]
    fn test_shares_network_with_property_the_first_bits_decide(
        network in any_network(),
        position in any::<u8>(),
        reach in any_reach(),
    ) {
        prop_assume!(network.own_ip == network.own_ip.to_canonical());
        let position = position % width_of(network.own_ip);
        let other_ip = flip_bit(network.own_ip, position);
        prop_assume!(other_ip == other_ip.to_canonical());
        let surroundings = at_home(&[network], reach);

        prop_assert!(surroundings.shares_network_with(network.own_ip));
        prop_assert_eq!(
            surroundings.shares_network_with(other_ip),
            position >= network.prefix_length,
        );
    }

    #[test]
    fn test_shares_network_with_property_the_two_families_never_mix(
        older_ip in any::<Ipv4Addr>(),
        newer_ip in any::<Ipv6Addr>(),
        reach in any_reach(),
    ) {
        prop_assume!(newer_ip.to_canonical().is_ipv6());
        let older = Network { own_ip: older_ip.into(), prefix_length: 0 };
        let newer = Network { own_ip: newer_ip.into(), prefix_length: 0 };
        let among_older = at_home(&[older], reach);
        let among_newer = at_home(&[newer], reach);

        prop_assert!(!among_older.shares_network_with(newer_ip.into()));
        prop_assert!(!among_newer.shares_network_with(older_ip.into()));
    }

    #[test]
    fn test_shares_network_with_property_a_disguised_address_counts_as_its_own(
        network in any_network(),
        ip in any::<Ipv4Addr>(),
        reach in any_reach(),
    ) {
        let surroundings = at_home(&[network], reach);
        let disguised_ip = IpAddr::from(ip.to_ipv6_mapped());

        prop_assert_eq!(
            surroundings.shares_network_with(disguised_ip),
            surroundings.shares_network_with(ip.into()),
        );
    }

    #[test]
    fn test_write_plainly_property_one_place_is_written_one_way(
        ip in any::<Ipv4Addr>(),
        port in any::<u16>(),
        flow_label in any::<u32>(),
        scope in any::<u32>(),
        newer_ip in any::<Ipv6Addr>(),
    ) {
        prop_assume!(newer_ip.to_canonical().is_ipv6());
        let disguised = ip.to_ipv6_mapped();
        let disguised = SocketAddrV6::new(disguised, port, flow_label, scope);
        let newer = SocketAddrV6::new(newer_ip, port, flow_label, scope);

        prop_assert_eq!(
            write_plainly(disguised.into()),
            SocketAddr::from((ip, port)),
        );
        prop_assert_eq!(
            write_plainly(newer.into()),
            SocketAddr::from((newer_ip, port)),
        );
    }

    #[test]
    fn test_allows_property_the_switch_closes_every_other_network(
        networks in prop::collection::vec(any_network(), 0..4),
        ip in any::<IpAddr>(),
    ) {
        let open = at_home(&networks, NetworkReach::AnyNetwork);
        let closed = at_home(&networks, NetworkReach::SameNetworkOnly);

        prop_assert!(open.allows(ip));
        prop_assert_eq!(closed.allows(ip), closed.shares_network_with(ip));
    }

    #[test]
    fn test_describe_link_to_property_names_the_shared_network(
        networks in prop::collection::vec(any_network(), 0..4),
        ip in any::<IpAddr>(),
        reach in any_reach(),
    ) {
        let surroundings = at_home(&networks, reach);
        let expected_link = if surroundings.shares_network_with(ip) {
            RunnerLink::LocalNetwork
        } else {
            RunnerLink::Direct
        };

        prop_assert_eq!(surroundings.describe_link_to(ip), expected_link);
    }
}
