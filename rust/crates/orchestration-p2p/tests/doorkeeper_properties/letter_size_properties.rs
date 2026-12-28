use std::net::SocketAddr;

use orchestration_p2p::doorkeeper::{Arrival, Letter, Route};
use orchestration_p2p::sealed_datagram::SEAL_LENGTH;
use proptest::prelude::*;

use crate::station::{
    MILLISECOND, MINUTE, SECOND, STATION_CASES, any_packet, any_place,
    any_start, link, pair, read_out, take_letters, two_stations,
};

const SMALLEST_QUIC_ROAD: usize = 1200;
const MOST_BYTES_BACK: usize = 2;
const NARROWEST_INTERNET_ROAD: usize = 1280;
const IP_AND_UDP_HEADS: usize = 48;
const PLACE_COUNT: u16 = 12;
const LETTERS_AT_FIRST_CONTACT: usize = 4;

fn count_bytes(letters: &[Letter]) -> usize {
    letters.iter().map(|letter| letter.datagram.len()).sum()
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(STATION_CASES))]

    #[test]
    fn test_greet_property_a_road_too_narrow_for_packets_is_never_used(
        (mut laptop, mut home) in two_stations(),
        now in any_start(),
        widest in 1..SMALLEST_QUIC_ROAD + SEAL_LENGTH,
    ) {
        pair(&mut laptop, &mut home)?;

        let greeting = laptop.greet(&home, now)?;
        let (from_laptop, from_home) = (laptop.place, home.place);
        let questions = read_out(&greeting, from_laptop, &mut home, now)?;
        let proofs = read_out(&questions[0], from_home, &mut laptop, now)?;
        let answers = read_out(&proofs[0], from_laptop, &mut home, now)?;

        let letters = [vec![greeting], questions, proofs, answers].concat();
        prop_assert_eq!(letters.len(), LETTERS_AT_FIRST_CONTACT);
        for letter in letters {
            prop_assert!(letter.datagram.len() > widest);
        }
    }

    #[test]
    fn test_greet_property_every_letter_fits_where_quic_fits(
        (mut laptop, mut home) in two_stations(),
        own_place_count in 0_u16..300,
        now in any_start(),
    ) {
        pair(&mut laptop, &mut home)?;
        let mut own_places = Vec::new();
        for port in 1..=own_place_count {
            own_places.push(SocketAddr::new(laptop.place.ip(), port));
        }
        laptop.doorkeeper.stand_at(own_places);

        let greeting =
            laptop.doorkeeper.greet(&home.key(), home.place, now)?;
        let mut letters = Vec::from_iter(greeting);
        let datagram = letters[0].datagram.clone();
        let arrival = home.hear(&datagram, laptop.place, now)?;

        letters.extend(take_letters(arrival));
        prop_assert!(letters.len() > 1);
        for letter in letters {
            let length_on_the_road = letter.datagram.len() + IP_AND_UDP_HEADS;
            prop_assert!(length_on_the_road <= NARROWEST_INTERNET_ROAD);
        }
    }

    #[test]
    fn test_receive_property_an_unproven_place_never_gets_much_more_back(
        (mut laptop, mut home) in two_stations(),
        packets in prop::collection::vec(any_packet(), 1..20),
        base_place in any_place(),
        greets in prop::collection::vec(any::<bool>(), 20),
        start in any_start(),
    ) {
        prop_assume!(base_place.ip() != laptop.place.ip());
        pair(&mut laptop, &mut home)?;
        link(&mut laptop, &mut home, start)?;
        let mut now = start + SECOND;

        for (packet, is_greeting) in packets.iter().zip(greets) {
            now += 300 * MILLISECOND;
            let datagram = if is_greeting {
                laptop.greet(&home, now)?.datagram
            } else {
                laptop.send(&home, packet, now)?.remove(0).datagram
            };
            for port in 1..=PLACE_COUNT {
                let mut place = base_place;
                place.set_port(port);
                let copied_at = now + u64::from(port) * MILLISECOND;
                let arrival = home.hear(&datagram, place, copied_at)?;
                let bytes_back = count_bytes(&take_letters(arrival));
                prop_assert!(bytes_back <= MOST_BYTES_BACK * datagram.len());
            }
        }
    }

    #[test]
    fn test_receive_property_a_question_is_no_longer_than_the_greeting(
        (mut laptop, mut home) in two_stations(),
        [detour, stranger_place] in [any_place(), any_place()],
        word_length in 24..SMALLEST_QUIC_ROAD / 2,
        held_back_for in 20 * SECOND..4 * MINUTE,
        start in any_start(),
    ) {
        prop_assume!(detour != home.place);
        pair(&mut laptop, &mut home)?;
        link(&mut laptop, &mut home, start)?;
        let now = start + SECOND;
        let word = home.send_last(&laptop, &vec![0x40; word_length], now)?;
        let small_greeting =
            read_out(&word, detour, &mut laptop, now)?.remove(0);

        let later = now + held_back_for;
        let questions =
            read_out(&small_greeting, stranger_place, &mut home, later)?;

        prop_assert_eq!(questions.len(), 1);
        let greeting_length = small_greeting.datagram.len();
        prop_assert!(questions[0].datagram.len() <= greeting_length);
    }

    #[test]
    fn test_receive_property_a_small_question_still_proves_a_new_place(
        (mut laptop, mut home) in two_stations(),
        new_place in any_place(),
        packet_length in 24..1200_usize,
        start in any_start(),
    ) {
        prop_assume!(new_place != laptop.place);
        pair(&mut laptop, &mut home)?;
        link(&mut laptop, &mut home, start)?;
        let now = start + SECOND;
        let packet = vec![0x40; packet_length];
        let letter = laptop.send(&home, &packet, now)?.remove(0);

        laptop.place = new_place;
        let arrival = home.hear(&letter.datagram, new_place, now)?;
        let question = take_letters(arrival).remove(0);
        let arrival = laptop.hear(&question.datagram, home.place, now)?;
        let answer = take_letters(arrival).remove(0);
        let route = Route {
            remote: new_place,
            local: Some(home.place),
        };
        let reached =
            home.doorkeeper.receive(&answer.datagram, route, now)?;

        let is_reached = matches!(reached, Arrival::Reached { .. });
        prop_assert!(is_reached);
        prop_assert_eq!(home.knows_way_to(&laptop), Some(new_place));
    }
}
