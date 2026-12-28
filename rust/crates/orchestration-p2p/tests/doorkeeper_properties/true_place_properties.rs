use std::collections::BTreeSet;
use std::net::SocketAddr;

use orchestration_p2p::doorkeeper::Arrival;
use orchestration_p2p::peer_error::PeerError;
use orchestration_p2p::sealed_datagram::SendTime;
use proptest::prelude::*;
use proptest::sample::Index;

use crate::station::{
    MILLISECOND, MINUTE, SECOND, STATION_CASES, Station, any_place, any_start,
    any_two_secrets, link, meet_at, pair, places_of, take_letters,
    two_stations,
};

const PACKET: [u8; 30] = [0x40; 30];
const SETTLING_WORDS: usize = 8;
const WORD_PAUSE: SendTime = 100 * MILLISECOND;
const LARGEST_SLOWNESS: SendTime = 4 * MINUTE;
const WAY_LIMIT: usize = 8;

fn talk_both_ways(
    laptop: &mut Station,
    home: &mut Station,
    now: SendTime,
) -> Result<BTreeSet<SocketAddr>, PeerError> {
    let words = laptop.send(home, &PACKET, now)?;
    for word in &words {
        home.hear(&word.datagram, laptop.place, now)?;
    }
    for reply in home.send(laptop, &PACKET, now)? {
        laptop.hear(&reply.datagram, home.place, now)?;
    }
    Ok(places_of(&words))
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(STATION_CASES))]

    #[test]
    fn test_send_packet_property_the_true_place_takes_over(
        (mut laptop, mut home) in two_stations(),
        stranger_places in prop::collection::btree_set(
            any_place(),
            1..2 * WAY_LIMIT,
        ),
        true_position in any::<Index>(),
        is_true_place_open in any::<bool>(),
        start in any_start(),
    ) {
        prop_assume!(!stranger_places.contains(&home.place));
        let true_place = home.place;
        pair(&mut laptop, &mut home)?;
        let mut places = Vec::from_iter(stranger_places.clone());
        if is_true_place_open {
            let position = true_position.index(places.len() + 1);
            places.insert(position, true_place);
        }
        let mut now = start;
        for place in places {
            now += MILLISECOND;
            meet_at(&mut laptop, &mut home, place, now)?;
        }

        let mut reached = BTreeSet::new();
        for _ in 0..SETTLING_WORDS {
            now += WORD_PAUSE;
            reached = talk_both_ways(&mut laptop, &mut home, now)?;
        }

        if is_true_place_open {
            prop_assert_eq!(reached, BTreeSet::from([true_place]));
            prop_assert_eq!(laptop.knows_way_to(&home), Some(true_place));
        } else {
            prop_assert!(!reached.is_empty());
            prop_assert!(reached.is_subset(&stranger_places));
        }
    }

    #[test]
    fn test_receive_property_a_copy_at_another_own_address_turns_nothing_away(
        (mut laptop, mut home) in two_stations(),
        other_home_place in any_place(),
        copied_greetings in prop::collection::vec(any::<bool>(), 1..12),
        start in any_start(),
    ) {
        let home_place = home.place;
        prop_assume!(other_home_place != home_place);
        pair(&mut laptop, &mut home)?;
        link(&mut laptop, &mut home, start)?;

        let mut now = start;
        for is_greeting in copied_greetings {
            now += SECOND / 2;
            let datagram = if is_greeting {
                laptop.greet(&home, now)?.datagram
            } else {
                laptop.send(&home, &PACKET, now)?.remove(0).datagram
            };
            home.place = other_home_place;
            home.hear(&datagram, laptop.place, now)?;
            home.place = home_place;

            for letter in home.send(&laptop, &PACKET, now)? {
                prop_assert_eq!(letter.route.local, Some(home_place));
                prop_assert_eq!(letter.route.remote, laptop.place);
            }
        }
    }

    #[test]
    fn test_receive_property_an_answer_counts_only_where_it_was_asked(
        (mut laptop, mut home) in two_stations(),
        [asking_place, wrong_place] in [any_place(), any_place()],
        start in any_start(),
    ) {
        prop_assume!(asking_place != home.place);
        prop_assume!(asking_place != wrong_place);
        pair(&mut laptop, &mut home)?;
        link(&mut laptop, &mut home, start)?;
        let now = start + SECOND;
        let greeting = laptop.greet(&home, now)?;
        home.place = asking_place;
        let heard = home.hear(&greeting.datagram, laptop.place, now)?;
        let question = take_letters(heard).remove(1);
        let answers = laptop.hear(&question.datagram, asking_place, now)?;
        let answer = take_letters(answers).remove(0);

        home.place = wrong_place;
        let astray = home.hear(&answer.datagram, laptop.place, now)?;
        home.place = asking_place;
        let arrived = home.hear(&answer.datagram, laptop.place, now)?;

        prop_assert_eq!(astray, Arrival::Ignored);
        let is_reached = matches!(arrived, Arrival::Reached { .. });
        prop_assert!(is_reached);
    }

    #[test]
    fn test_receive_property_a_slow_clock_waits_for_nobody(
        secrets in any_two_secrets(),
        places in [any_place(), any_place()],
        slowness in 0..LARGEST_SLOWNESS,
        is_removed_instead in any::<bool>(),
        start in any_start(),
    ) {
        let mut laptop = Station::new(&secrets[0], places[0]);
        let mut home = Station::new(&secrets[1], places[1]);
        pair(&mut laptop, &mut home)?;
        if is_removed_instead {
            home.doorkeeper.know_only(&[], start)?;
        } else {
            home = Station::open_at(&secrets[1], places[1], start);
        }
        home.doorkeeper.remember(&laptop.address)?;

        let slow_time = start - slowness;
        let mut to_home = vec![laptop.greet(&home, slow_time)?];
        let mut is_reached = false;
        while let Some(letter) = to_home.pop() {
            let replies =
                home.hear(&letter.datagram, laptop.place, start)?;
            for reply in take_letters(replies) {
                let arrival =
                    laptop.hear(&reply.datagram, home.place, slow_time)?;
                is_reached |= matches!(arrival, Arrival::Reached { .. });
                to_home.extend(take_letters(arrival));
            }
        }

        prop_assert!(is_reached);
    }

    #[test]
    fn test_receive_property_a_named_place_is_told_from_a_copied_one(
        (mut laptop, mut home) in two_stations(),
        copy_places in prop::collection::btree_set(any_place(), 0..40),
        start in any_start(),
    ) {
        prop_assume!(!copy_places.contains(&laptop.place));
        pair(&mut laptop, &mut home)?;
        link(&mut laptop, &mut home, start)?;
        let now = start + MINUTE;
        let moved_to = SocketAddr::new(laptop.place.ip(), 1);
        prop_assume!(moved_to != laptop.place);
        prop_assume!(!copy_places.contains(&moved_to));
        laptop.place = moved_to;
        let greeting = laptop.greet(&home, now)?;

        for place in copy_places {
            home.hear(&greeting.datagram, place, now)?;
        }
        let heard = home.hear(&greeting.datagram, laptop.place, now)?;

        let letters = take_letters(heard);
        prop_assert_eq!(letters.len(), 2);
        prop_assert_eq!(
            places_of(&letters),
            BTreeSet::from([laptop.place]),
        );
    }
}
