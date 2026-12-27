use std::collections::BTreeSet;
use std::net::IpAddr;

use orchestration_p2p::network::Network;
use orchestration_p2p::surroundings::Surroundings;
use proptest::prelude::*;
use proptest::sample::Index;

use crate::address_book::{any_network, any_reach, at_home};

const MOST_PLACES: usize = 16;

fn list_own_ips(networks: &[Network]) -> BTreeSet<IpAddr> {
    let mut own_ips = BTreeSet::new();
    for network in networks {
        own_ips.insert(network.own_ip.to_canonical());
    }
    own_ips
}

prop_compose! {
    fn any_home()(
        networks in prop::collection::vec(any_network(), 0..40),
        reach in any_reach(),
    ) -> (Surroundings, BTreeSet<IpAddr>) {
        (at_home(&networks, reach), list_own_ips(&networks))
    }
}

proptest! {
    #[test]
    fn test_own_places_property_every_place_is_this_device(
        (home, own_ips) in any_home(),
        port in 1_u16..,
    ) {
        let places = home.own_places(port);

        prop_assert!(places.iter().all(|place| place.port() == port));
        prop_assert!(places.iter().all(|place| own_ips.contains(&place.ip())));
        prop_assert_eq!(places.len(), own_ips.len().min(MOST_PLACES));
    }

    #[test]
    fn test_all_own_places_property_none_is_left_out(
        (home, own_ips) in any_home(),
        port in 1_u16..,
    ) {
        let places = home.all_own_places(port);

        prop_assert_eq!(places.len(), own_ips.len());
        for place in places {
            prop_assert_eq!(place.port(), port);
            prop_assert!(own_ips.contains(&place.ip()));
        }
    }

    #[test]
    fn test_choose_source_property_only_an_address_still_owned_is_used(
        networks in prop::collection::vec(any_network(), 0..6),
        left_network in any_network(),
        position in any::<Index>(),
        reach in any_reach(),
    ) {
        let surroundings = at_home(&networks, reach);
        let left_ip = left_network.own_ip;

        let chosen = surroundings.choose_source(Some(left_ip));

        let own_ips = list_own_ips(&networks);
        let is_owned = own_ips.contains(&left_ip.to_canonical());
        prop_assert_eq!(chosen, is_owned.then_some(left_ip));
        prop_assert_eq!(surroundings.choose_source(None), None);
        if !networks.is_empty() {
            let own_ip = networks[position.index(networks.len())].own_ip;
            prop_assert_eq!(
                surroundings.choose_source(Some(own_ip)),
                Some(own_ip),
            );
        }
    }
}
