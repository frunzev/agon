use std::collections::BTreeSet;
use std::net::SocketAddr;

use agon_modules::devices::{PeerError, SendTime};
use proptest::prelude::*;

use crate::link::doorkeeper_properties::post_town::{
    HOME, LAPTOP, PostTown, Resident, Roads,
};
use crate::link::doorkeeper_properties::station::{
    MILLISECOND, SECOND, STATION_CASES, Station, answer_unheard, any_packet,
    any_place, any_start, any_two_secrets, exchange_letters, link, pair,
    places_of, take_letters, two_stations,
};

const TOWN_CASES: u32 = 24;
const WAY_LIMIT: usize = 8;
const CONFIRMED_WAY_LIMIT: usize = 3;
const PACKETS_ON_TRIAL: u64 = 4;
const LONGEST_LAG: SendTime = SECOND;
const SETTLING_WORDS: usize = 8;
const PACKET: [u8; 30] = [0x40; 30];
const PACKET_PAUSE: SendTime = 100 * MILLISECOND;
const PACKET_COUNT: SendTime = 200;
const LONGEST_SILENCE: SendTime = SECOND;

fn talk_from(
    laptop: &mut Station,
    home: &mut Station,
    place: SocketAddr,
    now: SendTime,
) -> Result<BTreeSet<SocketAddr>, PeerError> {
    laptop.place = place;
    laptop.doorkeeper.stand_at(vec![place]);
    for word in laptop.send(home, &PACKET, now)? {
        let arrival = home.hear(&word.datagram, place, now)?;
        exchange_letters(home, laptop, take_letters(arrival), now)?;
    }

    let replies = home.send(laptop, &PACKET, now)?;
    for reply in &replies {
        if reply.route.remote == place {
            let arrival = laptop.hear(&reply.datagram, home.place, now)?;
            exchange_letters(laptop, home, take_letters(arrival), now)?;
        }
    }
    Ok(places_of(&replies))
}

fn find_longest_silence(
    town: &PostTown,
    reader: usize,
    start: SendTime,
) -> SendTime {
    let mut heard_times = BTreeSet::from([start]);
    for ((heard_by, _), heard_at) in &town.heard {
        if *heard_by == reader {
            heard_times.insert(*heard_at);
        }
    }
    heard_times.insert(start + PACKET_COUNT * PACKET_PAUSE);
    let later_times = heard_times.iter().skip(1);
    let silences = heard_times.iter().zip(later_times);
    silences.map(|(from, to)| to - from).max().unwrap_or(0)
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(STATION_CASES))]

    #[test]
    fn test_send_packet_property_a_silent_old_place_is_left_behind(
        (mut laptop, mut home) in two_stations(),
        new_place in any_place(),
        start in any_start(),
        old_word_count in 0..12_u64,
        new_word_count in 1..12_u64,
        pause in 10 * MILLISECOND..5 * SECOND,
    ) {
        let old_place = laptop.place;
        prop_assume!(new_place != old_place);
        pair(&mut laptop, &mut home)?;
        link(&mut laptop, &mut home, start)?;
        let mut now = start;
        for _ in 0..old_word_count {
            now += pause;
            talk_from(&mut laptop, &mut home, old_place, now)?;
        }

        let moved_at = now;
        let mut reached = BTreeSet::new();
        for _ in 0..new_word_count {
            now += pause;
            reached = talk_from(&mut laptop, &mut home, new_place, now)?;
        }

        prop_assert!(reached.contains(&new_place));
        let is_tried_enough = new_word_count > PACKETS_ON_TRIAL;
        if is_tried_enough && now - moved_at > pause + LONGEST_LAG {
            prop_assert_eq!(reached, BTreeSet::from([new_place]));
        }
    }

    #[test]
    fn test_greet_property_only_the_first_answer_becomes_the_way(
        (mut laptop, mut home) in two_stations(),
        home_places in prop::collection::btree_set(any_place(), 2..8),
        packet in any_packet(),
        start in any_start(),
    ) {
        pair(&mut laptop, &mut home)?;
        answer_unheard(&mut laptop, &mut home, start)?;
        let now = start + SECOND;
        let mut answers = Vec::new();
        for place in home_places {
            home.place = place;
            let greeting = laptop.greet(&home, now)?;
            let arrival = home.hear(&greeting.datagram, laptop.place, now)?;
            answers.push((place, take_letters(arrival).remove(0)));
        }

        for (place, answer) in &answers {
            laptop.hear(&answer.datagram, *place, now)?;
        }

        let reached = places_of(&laptop.send(&home, &packet, now)?);
        prop_assert_eq!(reached, BTreeSet::from([answers[0].0]));
    }

    #[test]
    fn test_send_packet_property_at_most_three_working_ways_are_used(
        (mut laptop, mut home) in two_stations(),
        places in prop::collection::btree_set(any_place(), 4..=WAY_LIMIT),
        start in any_start(),
    ) {
        pair(&mut laptop, &mut home)?;
        link(&mut laptop, &mut home, start)?;
        laptop
            .doorkeeper
            .stand_at(Vec::from_iter(places.iter().copied()));

        let mut now = start;
        let mut reached = BTreeSet::new();
        for _ in 0..SETTLING_WORDS {
            for place in &places {
                now += 10 * MILLISECOND;
                laptop.place = *place;
                let word = laptop.send(&home, &PACKET, now)?.remove(0);
                let arrival = home.hear(&word.datagram, *place, now)?;
                let letters = take_letters(arrival);
                exchange_letters(&mut home, &mut laptop, letters, now)?;
            }
            now += SECOND / 2;
            let replies = home.send(&laptop, &PACKET, now)?;
            for reply in &replies {
                laptop.place = reply.route.remote;
                laptop.hear(&reply.datagram, home.place, now)?;
            }
        }
        for _ in 0..=PACKETS_ON_TRIAL {
            reached = places_of(&home.send(&laptop, &PACKET, now)?);
        }

        prop_assert!(!reached.is_empty());
        prop_assert!(reached.len() <= CONFIRMED_WAY_LIMIT, "{:?}", reached);
    }

    #[test]
    fn test_send_packet_property_only_a_few_places_get_a_packet(
        (mut laptop, mut home) in two_stations(),
        other_places in prop::collection::btree_set(any_place(), 1..20),
        start in any_start(),
    ) {
        pair(&mut laptop, &mut home)?;
        link(&mut laptop, &mut home, start)?;
        let mut newest_place = laptop.place;

        let mut now = start;
        for place in other_places {
            now += 10 * MILLISECOND;
            let reached = talk_from(&mut laptop, &mut home, place, now)?;
            prop_assert!(reached.len() <= WAY_LIMIT);
            newest_place = place;
        }
        let mut reached = BTreeSet::new();
        for _ in 0..SETTLING_WORDS {
            now += SECOND / 2;
            reached = talk_from(&mut laptop, &mut home, newest_place, now)?;
        }

        prop_assert_eq!(reached, BTreeSet::from([newest_place]));
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(TOWN_CASES))]

    #[test]
    fn test_receive_property_two_devices_with_many_addresses_stay_linked(
        secrets in any_two_secrets(),
        laptop_places in prop::collection::btree_set(any_place(), 1..4),
        home_places in prop::collection::btree_set(any_place(), 1..4),
        losses in prop::collection::vec(prop::bool::weighted(0.05), 97),
        delay in 1..200_u64,
        start in any_start(),
    ) {
        prop_assume!(laptop_places.is_disjoint(&home_places));
        let laptop_places = Vec::from_iter(laptop_places);
        let home_places = Vec::from_iter(home_places);
        let mut laptop = Station::new(&secrets[0], laptop_places[0]);
        let mut home = Station::new(&secrets[1], home_places[0]);
        pair(&mut laptop, &mut home)?;
        let laptop = Resident::new(laptop, laptop_places);
        let home = Resident::new(home, home_places);
        let roads = Roads {
            straight: delay * MILLISECOND,
            home_to_thief: 0,
            thief_to_laptop: 0,
        };
        let mut town = PostTown::new([laptop, home], roads);

        for call in 0..4 {
            let now = start + call * SECOND / 2;
            town.deliver_until(now)?;
            town.call(LAPTOP, now)?;
        }
        let start = start + 3 * SECOND;
        town.losses = losses;
        for packet_number in 0..PACKET_COUNT {
            let now = start + packet_number * PACKET_PAUSE;
            town.deliver_until(now)?;
            town.talk(LAPTOP, now)?;
            town.talk(HOME, now)?;
        }

        for reader in [LAPTOP, HOME] {
            let silence = find_longest_silence(&town, reader, start);
            prop_assert!(silence <= LONGEST_SILENCE, "{}", silence);
        }
    }
}
