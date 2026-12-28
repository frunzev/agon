use std::collections::BTreeSet;
use std::net::SocketAddr;

use orchestration_p2p::doorkeeper::Arrival;
use orchestration_p2p::peer_error::PeerError;
use orchestration_p2p::sealed_datagram::SendTime;
use proptest::prelude::*;

use crate::station::{
    MILLISECOND, MINUTE, SECOND, STATION_CASES, Station, any_packet,
    any_place, any_start, exchange_letters, link, pair, places_of,
    take_letters, two_stations,
};

fn is_heard(
    writer: &mut Station,
    reader: &mut Station,
    packet: &[u8],
    now: SendTime,
) -> Result<bool, PeerError> {
    for letter in writer.send(reader, packet, now)? {
        if letter.route.remote == reader.place {
            let arrival = reader.hear(&letter.datagram, writer.place, now)?;
            return Ok(matches!(arrival, Arrival::Packet { .. }));
        }
    }
    Ok(false)
}

fn two_stations_and_a_place()
-> impl Strategy<Value = (Station, Station, SocketAddr)> {
    (two_stations(), any_place()).prop_filter_map(
        "the other place is not the one of the laptop",
        |((laptop, home), place)| {
            (place != laptop.place).then_some((laptop, home, place))
        },
    )
}

fn move_and_greet(
    mover: &mut Station,
    waiting: &mut Station,
    new_place: SocketAddr,
    now: SendTime,
) -> Result<(), PeerError> {
    mover.place = new_place;
    link(mover, waiting, now)
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(STATION_CASES))]

    #[test]
    fn test_receive_property_a_moving_device_is_heard_on_every_network(
        (mut laptop, mut home) in two_stations(),
        new_places in prop::collection::vec(any_place(), 1..8),
        packet in any_packet(),
        start in any_start(),
        home_moves in any::<bool>(),
    ) {
        pair(&mut laptop, &mut home)?;
        link(&mut laptop, &mut home, start)?;
        let mut now = start;
        let (mover, waiting) = if home_moves {
            (&mut home, &mut laptop)
        } else {
            (&mut laptop, &mut home)
        };

        for new_place in new_places {
            now += SECOND;
            move_and_greet(mover, waiting, new_place, now)?;

            prop_assert_eq!(waiting.knows_way_to(mover), Some(new_place));
            prop_assert!(is_heard(mover, waiting, &packet, now)?);
            prop_assert!(is_heard(waiting, mover, &packet, now)?);
        }
    }

    #[test]
    fn test_places_of_property_no_place_heard_lately_is_missing(
        (mut laptop, mut home) in two_stations(),
        new_places in prop::collection::btree_set(any_place(), 1..8),
        inner_place in any_place(),
        start in any_start(),
    ) {
        prop_assume!(!new_places.contains(&laptop.place));
        let true_place = laptop.place;
        let own_places = vec![true_place, inner_place];
        pair(&mut laptop, &mut home)?;
        link(&mut laptop, &mut home, start)?;

        let mut now = start;
        for new_place in new_places.iter().skip(1) {
            now += SECOND;
            let greeting =
                laptop.greet_naming(own_places.clone(), &home, now)?;
            let question =
                home.hear(&greeting.datagram, *new_place, now)?;
            for letter in take_letters(question) {
                laptop.place = inner_place;
                let replies = laptop.hear(&letter.datagram, home.place, now)?;
                laptop.place = true_place;
                for reply in take_letters(replies) {
                    home.hear(&reply.datagram, *new_place, now)?;
                }
            }
        }

        let mut expected = BTreeSet::from([true_place]);
        expected.extend(new_places.iter().skip(1));
        let places = home.doorkeeper.places_of(&laptop.key());
        prop_assert_eq!(places, expected);
    }

    #[test]
    fn test_receive_property_a_new_place_must_answer_before_it_is_used(
        (mut laptop, mut home, new_place) in two_stations_and_a_place(),
        packet in any_packet(),
        start in any_start(),
        greets in any::<bool>(),
    ) {
        let old_place = laptop.place;
        pair(&mut laptop, &mut home)?;
        link(&mut laptop, &mut home, start)?;
        let now = start + SECOND;
        let datagram = if greets {
            laptop.greet(&home, now)?.datagram
        } else {
            laptop.send(&home, &packet, now)?.remove(0).datagram
        };

        laptop.place = new_place;
        let arrival = home.hear(&datagram, new_place, now)?;

        let before_answer = places_of(&home.send(&laptop, &packet, now)?);
        let letters = take_letters(arrival);
        prop_assert_eq!(before_answer, BTreeSet::from([old_place]));
        prop_assert_eq!(places_of(&letters), BTreeSet::from([new_place]));
        exchange_letters(&mut home, &mut laptop, letters, now)?;
        prop_assert_eq!(home.knows_way_to(&laptop), Some(new_place));
    }

    #[test]
    fn test_receive_property_a_moved_device_is_heard_before_it_is_asked(
        (mut laptop, mut home, new_place) in two_stations_and_a_place(),
        packet in any_packet(),
        start in any_start(),
    ) {
        pair(&mut laptop, &mut home)?;
        link(&mut laptop, &mut home, start)?;

        let later = start + SECOND;
        let letter = laptop.send(&home, &packet, later)?.remove(0);
        let arrival = home.hear(&letter.datagram, new_place, later)?;

        let is_heard = matches!(
            &arrival,
            Arrival::Packet { contents, .. } if *contents == packet,
        );
        prop_assert!(is_heard);
        prop_assert_eq!(
            places_of(&take_letters(arrival)),
            BTreeSet::from([new_place]),
        );
    }

    #[test]
    fn test_receive_property_a_device_that_moves_while_greeting_greets_again(
        (mut laptop, mut home, new_place) in two_stations_and_a_place(),
        packet in any_packet(),
        start in any_start(),
    ) {
        pair(&mut laptop, &mut home)?;
        let greeting = laptop.greet(&home, start)?;
        let questions = home.hear(&greeting.datagram, laptop.place, start)?;
        let question = take_letters(questions).remove(0);
        laptop.hear(&question.datagram, home.place, start)?;

        laptop.place = new_place;
        let later = start + SECOND;
        prop_assert_eq!(laptop.send(&home, &packet, later)?, vec![]);

        link(&mut laptop, &mut home, later)?;
        prop_assert_eq!(home.knows_way_to(&laptop), Some(new_place));
    }

    #[test]
    fn test_receive_property_a_copied_packet_moves_nothing(
        (mut laptop, mut home, thief_place) in two_stations_and_a_place(),
        packet in any_packet(),
        start in any_start(),
        delay in SECOND + 1..4 * MINUTE,
    ) {
        pair(&mut laptop, &mut home)?;
        link(&mut laptop, &mut home, start)?;
        let now = start + SECOND;
        let letter = laptop.send_last(&home, &packet, now)?;
        home.hear(&letter.datagram, laptop.place, now)?;

        let copied = home.hear(&letter.datagram, thief_place, now + delay)?;

        prop_assert_eq!(take_letters(copied), vec![]);
        prop_assert_eq!(home.knows_way_to(&laptop), Some(laptop.place));
    }

    #[test]
    fn test_receive_property_a_new_place_is_asked_once_at_a_time(
        (mut laptop, mut home, new_place) in two_stations_and_a_place(),
        packets in prop::collection::vec(any_packet(), 2..10),
        start in any_start(),
    ) {
        pair(&mut laptop, &mut home)?;
        link(&mut laptop, &mut home, start)?;
        let mut now = start + SECOND;
        let mut question_count = 0;

        for packet in packets {
            now += MILLISECOND;
            let letter = laptop.send_last(&home, &packet, now)?;
            let arrival = home.hear(&letter.datagram, new_place, now)?;
            question_count += take_letters(arrival).len();
        }

        prop_assert_eq!(question_count, 1);
    }

    #[test]
    fn test_receive_property_a_lost_question_is_soon_repeated(
        (mut laptop, mut home, new_place) in two_stations_and_a_place(),
        packet in any_packet(),
        start in any_start(),
        waiting in 300 * MILLISECOND..2 * SECOND,
    ) {
        pair(&mut laptop, &mut home)?;
        link(&mut laptop, &mut home, start)?;

        for now in [start + SECOND, start + SECOND + waiting] {
            let letter = laptop.send_last(&home, &packet, now)?;
            let arrival = home.hear(&letter.datagram, new_place, now)?;

            prop_assert_eq!(take_letters(arrival).len(), 1);
        }
    }

    #[test]
    fn test_known_addresses_property_the_newest_told_places_are_kept(
        (mut laptop, home) in two_stations(),
        told in prop::collection::vec(
            prop::collection::vec(any_place(), 0..4),
            1..4,
        ),
    ) {
        let mut newest = home.address.clone();
        for places in told {
            newest.direct_addresses = places;
            laptop.doorkeeper.remember(&newest)?;
        }

        prop_assert_eq!(laptop.doorkeeper.known_addresses(), vec![newest]);
    }

    #[test]
    fn test_remember_property_a_known_device_keeps_its_way(
        (mut laptop, mut home) in two_stations(),
        other_places in prop::collection::vec(any_place(), 0..4),
        start in any_start(),
    ) {
        pair(&mut laptop, &mut home)?;
        link(&mut laptop, &mut home, start)?;
        let mut told_again = laptop.address.clone();
        told_again.direct_addresses = other_places;

        home.doorkeeper.remember(&told_again)?;

        prop_assert_eq!(home.knows_way_to(&laptop), Some(laptop.place));
    }
}
