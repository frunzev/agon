use std::collections::BTreeSet;

use agon_modules::devices::SendTime;
use proptest::prelude::*;
use proptest::sample::Index;

use crate::link::doorkeeper_properties::station::{
    MINUTE, SECOND, STATION_CASES, any_place, any_start, exchange_letters,
    link, pair, places_of, take_letters, two_stations,
};

const MOST_NAMED_PLACES: usize = 66;
const PACKET: [u8; 30] = [0x40; 30];
const WORD_PAUSE: SendTime = SECOND / 2;
const WORDS_BEYOND_EVERY_MEMORY: usize = 20;

proptest! {
    #![proptest_config(ProptestConfig::with_cases(STATION_CASES))]

    #[test]
    fn test_receive_property_only_places_left_behind_are_forgotten(
        (mut laptop, mut home) in two_stations(),
        old_places in prop::collection::btree_set(any_place(), 1..6),
        kept in prop::collection::vec(any::<bool>(), 6),
        new_place in any_place(),
        clock_step_back in 0..4 * MINUTE,
        start in any_start(),
    ) {
        prop_assume!(!old_places.contains(&new_place));
        pair(&mut laptop, &mut home)?;
        let mut now = start + clock_step_back;
        for old_place in &old_places {
            now += SECOND;
            laptop.place = *old_place;
            let own_places = Vec::from_iter(old_places.clone());
            let greeting = laptop.greet_naming(own_places, &home, now)?;
            exchange_letters(&mut laptop, &mut home, vec![greeting], now)?;
        }
        let known_places = home.doorkeeper.places_of(&laptop.key());
        prop_assert_eq!(&known_places, &old_places);

        let mut own_places = BTreeSet::from([new_place]);
        for (old_place, is_kept) in old_places.iter().zip(&kept) {
            if *is_kept {
                own_places.insert(*old_place);
            }
        }
        laptop.place = new_place;
        let mut laptop_time = now - clock_step_back;
        for _ in 0..3 {
            now += SECOND;
            laptop_time += SECOND;
            let named_places = Vec::from_iter(own_places.clone());
            let greeting =
                laptop.greet_naming(named_places, &home, laptop_time)?;
            let heard = home.hear(&greeting.datagram, new_place, now)?;
            for letter in take_letters(heard) {
                let replies =
                    laptop.hear(&letter.datagram, home.place, laptop_time)?;
                for reply in take_letters(replies) {
                    home.hear(&reply.datagram, new_place, now)?;
                }
            }
        }

        prop_assert_eq!(home.doorkeeper.places_of(&laptop.key()), own_places);
    }

    #[test]
    fn test_send_packet_property_a_dead_place_is_left_after_a_move(
        (mut laptop, mut home) in two_stations(),
        places in prop::array::uniform3(any_place()),
        start in any_start(),
    ) {
        let [left_place, dying_place, new_place] = places;
        prop_assume!(BTreeSet::from(places).len() == places.len());
        pair(&mut laptop, &mut home)?;
        let mut now = start;
        let stays = [
            (left_place, vec![left_place, dying_place]),
            (dying_place, vec![left_place, dying_place]),
            (new_place, vec![dying_place, new_place]),
        ];
        for (place, own_places) in stays {
            now += SECOND;
            laptop.place = place;
            let greeting = laptop.greet_naming(own_places, &home, now)?;
            exchange_letters(&mut laptop, &mut home, vec![greeting], now)?;
        }

        let mut reached = BTreeSet::new();
        for _ in 0..WORDS_BEYOND_EVERY_MEMORY {
            now += WORD_PAUSE;
            for word in laptop.send(&home, &PACKET, now)? {
                home.hear(&word.datagram, new_place, now)?;
            }
            let replies = home.send(&laptop, &PACKET, now)?;
            for reply in &replies {
                if reply.route.remote == new_place {
                    laptop.hear(&reply.datagram, home.place, now)?;
                }
            }
            reached = places_of(&replies);
        }

        prop_assert_eq!(reached, BTreeSet::from([new_place]));
    }

    #[test]
    fn test_receive_property_a_late_greeting_forgets_no_newer_place(
        (mut laptop, mut home) in two_stations(),
        new_place in any_place(),
        stranger_place in any_place(),
        held_back_for in SECOND..9 * SECOND,
        comes_from_old_place in any::<bool>(),
        start in any_start(),
    ) {
        let old_place = laptop.place;
        prop_assume!(new_place != old_place);
        pair(&mut laptop, &mut home)?;
        link(&mut laptop, &mut home, start)?;
        let held_back = laptop.greet(&home, start + SECOND)?;
        laptop.place = new_place;
        link(&mut laptop, &mut home, start + 2 * SECOND)?;

        let now = start + 2 * SECOND + held_back_for;
        let from = if comes_from_old_place {
            old_place
        } else {
            stranger_place
        };
        home.hear(&held_back.datagram, from, now)?;

        prop_assert_eq!(home.knows_way_to(&laptop), Some(new_place));
    }

    #[test]
    fn test_receive_property_a_greeting_of_a_wrong_clock_forgets_no_place(
        (mut laptop, mut home) in two_stations(),
        new_place in any_place(),
        stranger_place in any_place(),
        clock_error in MINUTE..4 * MINUTE,
        start in any_start(),
    ) {
        prop_assume!(new_place != laptop.place);
        pair(&mut laptop, &mut home)?;
        let recorded = laptop.greet(&home, start + clock_error)?;
        laptop.hear(&[], home.place, start)?;
        laptop.place = new_place;
        link(&mut laptop, &mut home, start + SECOND)?;

        let now = start + 2 * SECOND;
        home.hear(&recorded.datagram, stranger_place, now)?;

        prop_assert_eq!(home.knows_way_to(&laptop), Some(new_place));
    }

    #[test]
    fn test_receive_property_a_shortened_list_forgets_nothing(
        (mut laptop, mut home) in two_stations(),
        other_places in prop::collection::btree_set(
            any_place(),
            MOST_NAMED_PLACES..MOST_NAMED_PLACES + 20,
        ),
        position in any::<Index>(),
        start in any_start(),
    ) {
        let old_place = laptop.place;
        prop_assume!(!other_places.contains(&old_place));
        pair(&mut laptop, &mut home)?;
        link(&mut laptop, &mut home, start)?;
        let other_places = Vec::from_iter(other_places);

        laptop.place = other_places[position.index(other_places.len())];
        let now = start + SECOND;
        let greeting = laptop.greet_naming(other_places, &home, now)?;
        home.hear(&greeting.datagram, laptop.place, now)?;

        let places = home.doorkeeper.places_of(&laptop.key());
        prop_assert!(places.contains(&old_place));
    }
}
