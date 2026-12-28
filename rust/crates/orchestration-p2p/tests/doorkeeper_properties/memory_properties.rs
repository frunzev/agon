use std::net::SocketAddr;

use orchestration_p2p::doorkeeper::Arrival;
use orchestration_p2p::peer_error::PeerError;
use orchestration_p2p::sealed_datagram::SendTime;
use proptest::prelude::*;
use proptest::sample::Index;

use crate::station::{
    MILLISECOND, SECOND, STATION_CASES, answer_unheard, any_place, any_start,
    pair, read_out, two_stations,
};

const OPEN_QUESTION_LIMIT: usize = 64;
const REMEMBERED_GREETING_LIMIT: u16 = 4096;
const GREETING_PAUSE: SendTime = 5 * MILLISECOND;
const LONG_MEMORY_CASES: u32 = 2;

proptest! {
    #![proptest_config(ProptestConfig::with_cases(STATION_CASES))]

    #[test]
    fn test_greet_property_only_the_newest_questions_stay_open(
        (mut laptop, mut home) in two_stations(),
        base_place in any_place(),
        place_count in 1_u16..100,
        answered in any::<Index>(),
        start in any_start(),
    ) {
        pair(&mut laptop, &mut home)?;
        answer_unheard(&mut laptop, &mut home, start)?;
        let mut greetings = Vec::new();
        for port in 1..=place_count {
            let place = SocketAddr::new(base_place.ip(), port);
            let now = start + SendTime::from(port) * MILLISECOND;
            let greeting =
                laptop.doorkeeper.greet(&home.key(), place, now)?;
            greetings.extend(greeting);
        }
        let position = answered.index(greetings.len());
        let greeting = &greetings[position];
        let now = start + SECOND;

        let answer = read_out(greeting, laptop.place, &mut home, now)?;
        let heard = laptop.hear(
            &answer[0].datagram,
            greeting.route.remote,
            now,
        )?;

        let is_reached = matches!(heard, Arrival::Reached { .. });
        let newer_count = greetings.len() - position;
        prop_assert_eq!(is_reached, newer_count <= OPEN_QUESTION_LIMIT);
    }
}

proptest! {
    #![proptest_config(ProptestConfig {
        cases: LONG_MEMORY_CASES,
        max_shrink_iters: LONG_MEMORY_CASES,
        ..ProptestConfig::default()
    })]

    #[test]
    fn test_receive_property_a_forgotten_greeting_is_never_new_again(
        (mut laptop, mut home) in two_stations(),
        base_place in any_place(),
        forgotten_count in 1_u16..20,
        start in any_start(),
    ) {
        pair(&mut laptop, &mut home)?;
        answer_unheard(&mut laptop, &mut home, start)?;
        let mut greetings = Vec::new();
        let mut now = start;
        for port in 1..=REMEMBERED_GREETING_LIMIT + forgotten_count {
            now += GREETING_PAUSE;
            let place = SocketAddr::new(base_place.ip(), port);
            let greeting =
                laptop.doorkeeper.greet(&home.key(), place, now)?;
            let greeting = greeting.ok_or(PeerError::Unreachable)?;
            let heard = home.hear(&greeting.datagram, laptop.place, now)?;
            prop_assert_ne!(heard, Arrival::Ignored);
            greetings.push(greeting);
        }

        for greeting in &greetings[..=usize::from(forgotten_count)] {
            let heard = home.hear(&greeting.datagram, laptop.place, now)?;
            prop_assert_eq!(heard, Arrival::Ignored);
        }
    }
}
