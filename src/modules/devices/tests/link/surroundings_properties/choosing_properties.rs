use std::net::{IpAddr, SocketAddr};

use proptest::prelude::*;

use crate::link::surroundings_properties::address_book::{
    at_home, home_network, neighbour_of,
};

fn any_places() -> impl Strategy<Value = Vec<SocketAddr>> {
    prop::collection::vec(any::<(IpAddr, u16)>(), 0..8).prop_map(|places| {
        Vec::from_iter(places.into_iter().map(SocketAddr::from))
    })
}

proptest! {
    #[test]
    fn test_choose_places_property_every_place_on_the_own_network_is_tried(
        network in home_network(),
        near_places in prop::collection::vec((any::<u32>(), 1_u16..), 0..4),
        others in any_places(),
        position in any::<prop::sample::Index>(),
    ) {
        let near_places = Vec::from_iter(near_places.into_iter().map(
            |(host, port)| neighbour_of(network, host, port),
        ));
        let mut places = others;
        let start = position.index(places.len() + 1);
        places.splice(start..start, near_places.iter().copied());

        let chosen = at_home(&[network]).choose_places(&places);

        for near_place in near_places {
            prop_assert!(chosen.contains(&near_place));
        }
    }

    #[test]
    fn test_choose_places_property_only_told_places_on_it_are_tried(
        network in home_network(),
        near_places in prop::collection::vec(any::<(u32, u16)>(), 0..4),
        others in any_places(),
    ) {
        let surroundings = at_home(&[network]);
        let mut places = others;
        for (host, port) in near_places {
            places.push(neighbour_of(network, host, port));
        }

        for place in surroundings.choose_places(&places) {
            prop_assert!(places.contains(&place));
            prop_assert!(surroundings.shares_network_with(place.ip()));
            prop_assert!(place.port() != 0);
        }
    }
}
