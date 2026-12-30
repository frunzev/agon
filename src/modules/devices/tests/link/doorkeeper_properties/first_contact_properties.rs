use agon_modules::devices::{Arrival, SendTime};
use proptest::prelude::*;

use crate::link::doorkeeper_properties::clocked::{call, is_heard, open_two};
use crate::link::doorkeeper_properties::station::{
    MILLISECOND, MINUTE, SECOND, STATION_CASES, any_packet, any_place,
    any_start, any_two_secrets, pair, read_out, two_stations,
};

const LARGEST_BELIEVED_ERROR: SendTime = 4 * MINUTE;
const LETTERS_UNTIL_ANSWERED: usize = 4;
const CALL_PAUSE: SendTime = 500 * MILLISECOND;
const LONGEST_ROAD: SendTime = 200 * MILLISECOND;

fn any_clock_error() -> impl Strategy<Value = [SendTime; 2]> {
    prop_oneof![
        (0..LARGEST_BELIEVED_ERROR).prop_map(|ahead| [ahead, 0]),
        (0..LARGEST_BELIEVED_ERROR).prop_map(|behind| [0, behind]),
    ]
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(STATION_CASES))]

    #[test]
    fn test_receive_property_a_device_is_answered_only_after_its_proof(
        (mut laptop, mut home) in two_stations(),
        start in any_start(),
    ) {
        pair(&mut laptop, &mut home)?;
        let greeting = laptop.greet(&home, start)?;

        let first = read_out(&greeting, laptop.place, &mut home, start)?;
        prop_assert_eq!(first.len(), 1);
        prop_assert!(first[0].datagram.len() <= greeting.datagram.len());
        let proofs = read_out(&first[0], home.place, &mut laptop, start)?;
        prop_assert_eq!(laptop.knows_way_to(&home), None);
        prop_assert_eq!(proofs.len(), 1);

        let last = read_out(&proofs[0], laptop.place, &mut home, start)?;
        prop_assert_eq!(last.len(), 1);
        prop_assert_eq!(home.knows_way_to(&laptop), Some(laptop.place));
        let heard = laptop.hear(&last[0].datagram, home.place, start)?;
        let is_reached = matches!(heard, Arrival::Reached { .. });
        prop_assert!(is_reached);
    }

    #[test]
    fn test_greet_property_one_call_is_enough_whatever_the_clocks_say(
        secrets in any_two_secrets(),
        places in [any_place(), any_place()],
        clock_error in any_clock_error(),
        is_caller_wrong in any::<bool>(),
        packet in any_packet(),
        start in any_start(),
    ) {
        let [mut caller, mut listener] = open_two(&secrets, places, start)?;
        let wrong = if is_caller_wrong {
            &mut caller
        } else {
            &mut listener
        };
        [wrong.ahead, wrong.behind] = clock_error;

        prop_assert!(call(&mut caller, &mut listener, start)?);

        let now = start + MILLISECOND;
        prop_assert!(is_heard(&mut caller, &mut listener, &packet, now)?);
        prop_assert!(is_heard(&mut listener, &mut caller, &packet, now)?);
    }

    #[test]
    fn test_greet_property_two_devices_that_call_at_once_find_each_other(
        secrets in any_two_secrets(),
        places in [any_place(), any_place()],
        clock_error in any_clock_error(),
        start in any_start(),
    ) {
        let [mut laptop, mut home] = open_two(&secrets, places, start)?;
        [laptop.ahead, laptop.behind] = clock_error;
        let laptop_time = laptop.time(start);
        let to_home = laptop.station.greet(&home.station, laptop_time)?;
        let to_laptop = home.station.greet(&laptop.station, start)?;

        let answer = home.hear(&to_home.datagram, places[0], start)?;
        let other_answer = laptop.hear(&to_laptop.datagram, places[1], start)?;
        let mut reached_count = 0;
        for (arrival, reader, from) in [
            (answer, &mut laptop, places[1]),
            (other_answer, &mut home, places[0]),
        ] {
            let Arrival::Replies(letters) = arrival else {
                return Err(TestCaseError::fail("a call got no reply"));
            };
            let heard = reader.hear(&letters[0].datagram, from, start)?;
            let is_reached = matches!(heard, Arrival::Reached { .. });
            reached_count += usize::from(is_reached);
        }

        prop_assert_eq!(reached_count, 2);
    }

    #[test]
    fn test_receive_property_one_lost_letter_delays_only_to_the_next_call(
        (mut laptop, mut home) in two_stations(),
        lost_position in 0..LETTERS_UNTIL_ANSWERED,
        road_time in 0..LONGEST_ROAD,
        start in any_start(),
    ) {
        pair(&mut laptop, &mut home)?;
        for is_first_call in [true, false] {
            let mut now = start;
            if !is_first_call {
                now += CALL_PAUSE + SECOND;
            }
            let mut letters = vec![laptop.greet(&home, now)?];
            for position in 0..LETTERS_UNTIL_ANSWERED {
                if is_first_call && position == lost_position {
                    break;
                }
                now += road_time;
                let Some(letter) = letters.first() else {
                    break;
                };
                letters = if position.is_multiple_of(2) {
                    read_out(letter, laptop.place, &mut home, now)?
                } else {
                    read_out(letter, home.place, &mut laptop, now)?
                };
            }
        }

        prop_assert_eq!(laptop.knows_way_to(&home), Some(home.place));
        prop_assert_eq!(home.knows_way_to(&laptop), Some(laptop.place));
    }
}
