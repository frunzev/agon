use orchestration_p2p::surroundings::NetworkReach;
use proptest::prelude::*;

use crate::address_book::{
    any_reach, at_home, closed_place, home_network, internet_place,
    neighbour_of, place_without_port,
};

const LAST_HEAD_START_ROUND: u32 = 1;
const LAST_ROUND: u32 = 10;

proptest! {
    #[test]
    fn test_choose_places_property_a_shared_network_comes_alone_first(
        network in home_network(),
        host in any::<u32>(),
        port in 1_u16..,
        others in prop::collection::vec(internet_place(), 0..6),
        position in any::<prop::sample::Index>(),
        round in 0..=LAST_HEAD_START_ROUND,
        reach in any_reach(),
    ) {
        let near = neighbour_of(network, host, port);
        let mut places = others;
        places.insert(position.index(places.len() + 1), near);

        let chosen = at_home(&[network], reach).choose_places(&places, round);

        prop_assert_eq!(chosen, vec![near]);
    }

    #[test]
    fn test_choose_places_property_the_internet_follows_when_nobody_answers(
        network in home_network(),
        near_hosts in prop::collection::vec(any::<u32>(), 0..3),
        others in prop::collection::vec(internet_place(), 1..6),
        round in LAST_HEAD_START_ROUND + 1..=LAST_ROUND,
    ) {
        let mut places = others;
        for host in near_hosts {
            places.push(neighbour_of(network, host, 500));
        }
        let surroundings = at_home(&[network], NetworkReach::AnyNetwork);

        let chosen = surroundings.choose_places(&places, round);

        for place in &places {
            prop_assert!(chosen.contains(place));
        }
    }

    #[test]
    fn test_choose_places_property_without_a_shared_network_none_waits(
        network in home_network(),
        places in prop::collection::vec(internet_place(), 1..6),
        round in 0..=LAST_ROUND,
    ) {
        let surroundings = at_home(&[network], NetworkReach::AnyNetwork);

        prop_assert_eq!(surroundings.choose_places(&places, round), places);
    }

    #[test]
    fn test_choose_places_property_the_switch_keeps_every_round_at_home(
        network in home_network(),
        near_hosts in prop::collection::vec(any::<u32>(), 0..3),
        others in prop::collection::vec(
            prop_oneof![internet_place(), closed_place()],
            0..6,
        ),
        round in 0..=LAST_ROUND,
    ) {
        let mut places = others;
        for host in near_hosts {
            places.push(neighbour_of(network, host, 500));
        }
        let surroundings = at_home(&[network], NetworkReach::SameNetworkOnly);

        for place in surroundings.choose_places(&places, round) {
            prop_assert!(surroundings.shares_network_with(place.ip()));
        }
    }

    #[test]
    fn test_choose_places_property_closed_places_elsewhere_are_never_tried(
        network in home_network(),
        places in prop::collection::vec(closed_place(), 1..8),
        round in 0..=LAST_ROUND,
        reach in any_reach(),
    ) {
        let surroundings = at_home(&[network], reach);

        for place in surroundings.choose_places(&places, round) {
            prop_assert!(surroundings.shares_network_with(place.ip()));
        }
    }

    #[test]
    fn test_choose_places_property_only_told_places_are_tried(
        network in home_network(),
        places in prop::collection::vec(
            prop_oneof![
                internet_place(),
                closed_place(),
                place_without_port(),
            ],
            0..8,
        ),
        round in 0..=LAST_ROUND,
        reach in any_reach(),
    ) {
        let chosen = at_home(&[network], reach).choose_places(&places, round);

        prop_assert!(chosen.iter().all(|place| places.contains(place)));
        prop_assert!(chosen.iter().all(|place| place.port() != 0));
    }
}
