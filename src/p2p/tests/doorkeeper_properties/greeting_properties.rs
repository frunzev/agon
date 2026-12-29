use std::collections::BTreeSet;

use orchestration_p2p::doorkeeper::{Arrival, Letter};
use orchestration_p2p::peer_error::PeerError;
use proptest::prelude::*;

use crate::any_secret::any_secret;
use crate::station::{
    MILLISECOND, MINUTE, SECOND, STATION_CASES, Station, answer_unheard,
    any_place, any_start, exchange_letters, link, pair, places_of,
    take_letters, two_stations,
};

const CLOCK_TOLERANCE: u64 = 5 * MINUTE;
const LETTERS_PER_INTRODUCTION: usize = 4;
const LONGEST_CLOCK_ERROR: u64 = 1_000_000 * MINUTE;
const PLACES_PER_GREETING: usize = 3;
const CALL_PAUSE: u64 = 500 * MILLISECOND;

fn answer_of(arrival: Arrival) -> Result<Letter, TestCaseError> {
    let Arrival::Replies(letters) = arrival else {
        return Err(TestCaseError::fail("no reply"));
    };
    letters
        .into_iter()
        .next()
        .ok_or_else(|| TestCaseError::fail("empty reply"))
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(STATION_CASES))]

    #[test]
    fn test_receive_property_one_greeting_is_answered_at_few_places(
        (mut laptop, mut home) in two_stations(),
        copy_places in prop::collection::btree_set(any_place(), 1..20),
        start in any_start(),
    ) {
        pair(&mut laptop, &mut home)?;
        let greeting = laptop.greet(&home, start)?;

        let mut answered_places = BTreeSet::new();
        for place in copy_places {
            let arrival = home.hear(&greeting.datagram, place, start)?;
            answered_places.extend(places_of(&take_letters(arrival)));
        }

        prop_assert!(answered_places.len() <= PLACES_PER_GREETING);
    }

    #[test]
    fn test_greet_property_both_devices_find_each_other(
        (mut laptop, mut home) in two_stations(),
        now in any_start(),
    ) {
        pair(&mut laptop, &mut home)?;

        link(&mut laptop, &mut home, now)?;

        prop_assert_eq!(laptop.knows_way_to(&home), Some(home.place));
        prop_assert_eq!(home.knows_way_to(&laptop), Some(laptop.place));
    }

    #[test]
    fn test_greet_property_a_device_never_paired_cannot_be_greeted(
        (mut laptop, home) in two_stations(),
        now in any_start(),
    ) {
        let greeting =
            laptop.doorkeeper.greet(&home.key(), home.place, now);

        prop_assert!(matches!(greeting, Err(PeerError::UnknownPeer)));
    }

    #[test]
    fn test_receive_property_a_recorded_greeting_is_answered_only_once(
        (mut laptop, mut home) in two_stations(),
        now in any_start(),
        listener_place in any_place(),
        waiting in SECOND + 1..10 * MINUTE,
        quick_waiting in 0..SECOND,
    ) {
        pair(&mut laptop, &mut home)?;
        let greeting = laptop.greet(&home, now)?;

        let first = home.hear(&greeting.datagram, laptop.place, now)?;
        let doubled = home.hear(
            &greeting.datagram,
            laptop.place,
            now + quick_waiting,
        )?;
        let replayed =
            home.hear(&greeting.datagram, listener_place, now + waiting)?;
        let repeated =
            home.hear(&greeting.datagram, laptop.place, now + waiting)?;

        prop_assert!(matches!(first, Arrival::Replies(_)));
        prop_assert_eq!(doubled, Arrival::Ignored);
        prop_assert_eq!(replayed, Arrival::Ignored);
        prop_assert_eq!(repeated, Arrival::Ignored);
    }

    #[test]
    fn test_receive_property_only_a_greeting_of_now_is_answered(
        (mut laptop, mut home) in two_stations(),
        now in any_start(),
        difference in 0..2 * CLOCK_TOLERANCE,
        home_is_ahead in any::<bool>(),
    ) {
        pair(&mut laptop, &mut home)?;
        let home_time =
            if home_is_ahead { now + difference } else { now - difference };
        let greeting = laptop.greet(&home, now)?;

        let arrival =
            home.hear(&greeting.datagram, laptop.place, home_time)?;

        let is_answered = matches!(arrival, Arrival::Replies(_));
        prop_assert_eq!(is_answered, difference <= CLOCK_TOLERANCE);
    }

    #[test]
    fn test_receive_property_an_answer_counts_only_from_the_greeted_place(
        (mut laptop, mut home) in two_stations(),
        now in any_start(),
        other_place in any_place(),
    ) {
        prop_assume!(other_place != home.place);
        pair(&mut laptop, &mut home)?;
        let answer = answer_unheard(&mut laptop, &mut home, now)?;

        let from_elsewhere =
            laptop.hear(&answer.datagram, other_place, now)?;
        let way_after_elsewhere = laptop.knows_way_to(&home);
        let from_home = laptop.hear(&answer.datagram, home.place, now)?;

        prop_assert_eq!(from_elsewhere, Arrival::Ignored);
        prop_assert_eq!(way_after_elsewhere, None);
        let expected_arrival = Arrival::Reached {
            endpoint_public_key: home.key(),
            answer: None,
        };
        prop_assert_eq!(from_home, expected_arrival);
    }

    #[test]
    fn test_receive_property_an_answer_counts_once_and_only_in_time(
        (mut laptop, mut home) in two_stations(),
        now in any_start(),
        delay in 0..10 * SECOND,
    ) {
        pair(&mut laptop, &mut home)?;
        let answer = answer_unheard(&mut laptop, &mut home, now)?;

        let arrival =
            laptop.hear(&answer.datagram, home.place, now + delay)?;
        let again = laptop.hear(&answer.datagram, home.place, now + delay)?;

        let is_reached = matches!(arrival, Arrival::Reached { .. });
        prop_assert_eq!(is_reached, delay <= 5 * SECOND);
        prop_assert_eq!(again, Arrival::Ignored);
    }

    #[test]
    fn test_receive_property_a_recorded_answer_fits_no_later_greeting(
        (mut laptop, mut home) in two_stations(),
        now in any_start(),
        waiting in 6 * SECOND..4 * MINUTE,
    ) {
        pair(&mut laptop, &mut home)?;
        let recorded = answer_unheard(&mut laptop, &mut home, now)?;
        let later = now + waiting;
        let next_greeting = laptop.greet(&home, later)?;

        let replayed = laptop.hear(&recorded.datagram, home.place, later)?;
        let way_after_replay = laptop.knows_way_to(&home);
        let answer = answer_of(home.hear(
            &next_greeting.datagram,
            laptop.place,
            later,
        )?)?;
        laptop.hear(&answer.datagram, home.place, later)?;

        prop_assert_eq!(replayed, Arrival::Ignored);
        prop_assert_eq!(way_after_replay, None);
        prop_assert_eq!(laptop.knows_way_to(&home), Some(home.place));
    }

    #[test]
    fn test_receive_property_a_greeting_never_answers_for_a_third_device(
        (mut laptop, mut home) in two_stations(),
        third_secret in any_secret(),
        third_place in any_place(),
        now in any_start(),
    ) {
        let mut third = Station::new(&third_secret, third_place);
        pair(&mut laptop, &mut home)?;
        pair(&mut third, &mut home)?;
        pair(&mut third, &mut laptop)?;
        let greeting = laptop.greet(&home, now)?;

        let arrival = third.hear(&greeting.datagram, laptop.place, now)?;
        let reflected = laptop.hear(&greeting.datagram, home.place, now)?;

        prop_assert_eq!(arrival, Arrival::Ignored);
        prop_assert_eq!(reflected, Arrival::Ignored);
    }

    #[test]
    fn test_greet_property_a_corrected_clock_does_not_silence_a_device(
        (mut laptop, mut home) in two_stations(),
        now in any_start(),
        clock_error in 2 * CLOCK_TOLERANCE..LONGEST_CLOCK_ERROR,
    ) {
        pair(&mut laptop, &mut home)?;
        let wrong_time = now + clock_error;
        laptop.greet(&home, wrong_time)?;

        let (home_key, home_place) = (home.key(), home.place);
        let too_soon = laptop.doorkeeper.greet(&home_key, home_place, now)?;
        link(&mut laptop, &mut home, now + CALL_PAUSE)?;

        prop_assert_eq!(too_soon, None);
        prop_assert_eq!(home.knows_way_to(&laptop), Some(laptop.place));
    }

    #[test]
    fn test_greet_property_many_calls_at_once_never_multiply(
        (mut laptop, mut home) in two_stations(),
        start in any_start(),
        call_count in 1..300_u64,
    ) {
        pair(&mut laptop, &mut home)?;
        let mut greetings = Vec::new();
        for call in 0..call_count {
            let now = start + call;
            let greeting =
                laptop.doorkeeper.greet(&home.key(), home.place, now)?;
            greetings.extend(greeting);
        }

        let now = start + call_count;
        let letter_count =
            exchange_letters(&mut laptop, &mut home, greetings, now)?;

        prop_assert!(letter_count <= LETTERS_PER_INTRODUCTION);
        prop_assert_eq!(laptop.knows_way_to(&home), Some(home.place));
        prop_assert_eq!(home.knows_way_to(&laptop), Some(laptop.place));
    }

    #[test]
    fn test_greet_property_a_lost_greeting_is_soon_repeated(
        (mut laptop, mut home) in two_stations(),
        start in any_start(),
        waiting in 300 * MILLISECOND..2 * SECOND,
    ) {
        pair(&mut laptop, &mut home)?;
        laptop.greet(&home, start)?;

        link(&mut laptop, &mut home, start + waiting)?;

        prop_assert_eq!(laptop.knows_way_to(&home), Some(home.place));
    }

    #[test]
    fn test_greet_property_many_lost_greetings_do_not_stop_a_later_one(
        (mut laptop, mut home) in two_stations(),
        lost_places in prop::collection::vec(any_place(), 1..40),
        now in any_start(),
    ) {
        pair(&mut laptop, &mut home)?;
        let mut later = now;
        for lost_place in lost_places {
            laptop.doorkeeper.greet(&home.key(), lost_place, later)?;
            later += MILLISECOND;
        }

        link(&mut laptop, &mut home, later)?;

        prop_assert_eq!(laptop.knows_way_to(&home), Some(home.place));
    }
}
