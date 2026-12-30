use agon_modules::devices::SendTime;
use proptest::prelude::*;

use crate::link::any_secret::any_secret;
use crate::link::doorkeeper_properties::clocked::{
    Clocked, call, is_heard, open_two,
};
use crate::link::doorkeeper_properties::station::{
    MILLISECOND, MINUTE, SECOND, STATION_CASES, Station, any_packet,
    any_place, any_start, any_two_secrets, pair,
};

const HOUR: SendTime = 60 * MINUTE;
const LARGEST_BELIEVED_ERROR: SendTime = 4 * MINUTE;
const CALL_PAUSE: SendTime = 500 * MILLISECOND;
const WORD_PAUSE: SendTime = 100 * MILLISECOND;
const HEALING_WORDS: SendTime = 12;
const WATCHED_WORDS: SendTime = 200;
const CALLS_UNTIL_ANSWERED: SendTime = 3;
const LARGEST_ERROR: SendTime = LARGEST_BELIEVED_ERROR - 1;
const LONG_WATCH_CASES: u32 = 24;
const PACKET: [u8; 30] = [0x40; 30];

fn any_clock_error() -> impl Strategy<Value = SendTime> {
    prop_oneof![Just(SendTime::MIN), Just(LARGEST_ERROR), 0..=LARGEST_ERROR]
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(STATION_CASES))]

    #[test]
    fn test_new_property_a_clock_set_right_after_opening_locks_nobody_out(
        secrets in any_two_secrets(),
        places in [any_place(), any_place()],
        clock_error in 0..24 * HOUR,
        waiting in 0..MINUTE,
        start in any_start(),
    ) {
        let opened_at = start + clock_error;
        let [mut visitor, mut home] = open_two(&secrets, places, opened_at)?;
        let mut answered_after = None;

        for call_number in 0..CALLS_UNTIL_ANSWERED {
            let now = start + waiting + call_number * CALL_PAUSE;
            if call(&mut visitor, &mut home, now)? {
                answered_after.get_or_insert(call_number);
            }
        }

        prop_assert!(answered_after.is_some());
    }

    #[test]
    fn test_know_only_property_a_removal_makes_no_new_device_wait(
        secrets in any_two_secrets(),
        earlier_secret in any_secret(),
        places in [any_place(), any_place()],
        slowness in 0..LARGEST_BELIEVED_ERROR,
        start in any_start(),
    ) {
        prop_assume!(!secrets.contains(&earlier_secret));
        let earlier = Station::new(&earlier_secret, places[0]);
        let mut visitor = Station::new(&secrets[0], places[0]);
        let mut home =
            Station::open_at(&secrets[1], places[1], start - HOUR);
        home.doorkeeper.know_only(&[earlier.address], start - MINUTE)?;
        home.doorkeeper.know_only(&[], start)?;

        pair(&mut visitor, &mut home)?;
        let mut home = Clocked::right(home);
        let mut visitor = Clocked::right(visitor);
        visitor.behind = slowness;

        prop_assert!(call(&mut visitor, &mut home, start + SECOND)?);
    }

    #[test]
    fn test_receive_property_a_corrected_and_restarted_device_is_heard_soon(
        secrets in any_two_secrets(),
        places in [any_place(), any_place()],
        new_place in any_place(),
        is_at_a_new_place in any::<bool>(),
        packet in any_packet(),
        clock_error in 0..LARGEST_BELIEVED_ERROR,
        start in any_start(),
    ) {
        let [mut laptop, mut home] = open_two(&secrets, places, start)?;
        laptop.ahead = clock_error;
        call(&mut laptop, &mut home, start + SECOND)?;
        is_heard(&mut laptop, &mut home, &packet, start + SECOND)?;

        let place = if is_at_a_new_place { new_place } else { places[0] };
        let restarted_at = start + 2 * SECOND;
        let restarted = Station::open_at(&secrets[0], place, restarted_at);
        laptop = Clocked::right(restarted);
        laptop.station.doorkeeper.remember(&home.station.address)?;
        let mut is_answered = false;
        for call_number in 1..=CALLS_UNTIL_ANSWERED {
            let now = restarted_at + call_number * CALL_PAUSE;
            is_answered |= call(&mut laptop, &mut home, now)?;
        }

        let now = restarted_at + 2 * SECOND;
        prop_assert!(is_answered);
        prop_assert!(is_heard(&mut laptop, &mut home, &packet, now)?);
        prop_assert!(is_heard(&mut home, &mut laptop, &packet, now)?);
    }

    #[test]
    fn test_receive_property_an_own_clock_set_back_loses_no_word(
        secrets in any_two_secrets(),
        places in [any_place(), any_place()],
        packet in any_packet(),
        steps_back in prop::collection::vec(
            2 * SECOND..LARGEST_BELIEVED_ERROR / 4,
            1..=4,
        ),
        start in any_start(),
    ) {
        let [mut laptop, mut home] = open_two(&secrets, places, start)?;
        let mut now = start + LARGEST_BELIEVED_ERROR;
        call(&mut laptop, &mut home, now)?;

        for step_back in steps_back {
            home.behind += step_back;
            now += WORD_PAUSE;
            prop_assert!(is_heard(&mut laptop, &mut home, &packet, now)?);
        }
    }
}

proptest! {
    #![proptest_config(ProptestConfig {
        cases: LONG_WATCH_CASES,
        max_shrink_iters: LONG_WATCH_CASES,
        ..ProptestConfig::default()
    })]

    #[test]
    fn test_receive_property_a_clock_step_silences_nobody_for_long(
        secrets in any_two_secrets(),
        places in [any_place(), any_place()],
        first_error in any_clock_error(),
        second_error in any_clock_error(),
        is_home_wrong in any::<bool>(),
        start in any_start(),
    ) {
        let [mut laptop, mut home] = open_two(&secrets, places, start)?;
        let start = start + LARGEST_BELIEVED_ERROR;
        let wrong = if is_home_wrong { &mut home } else { &mut laptop };
        wrong.ahead = first_error;
        call(&mut laptop, &mut home, start)?;
        prop_assert!(is_heard(&mut laptop, &mut home, &PACKET, start)?);

        let wrong = if is_home_wrong { &mut home } else { &mut laptop };
        wrong.ahead = second_error;
        let mut unheard = Vec::new();
        for word in 1..WATCHED_WORDS {
            let now = start + word * WORD_PAUSE;
            let to_home = is_heard(&mut laptop, &mut home, &PACKET, now)?;
            let to_laptop = is_heard(&mut home, &mut laptop, &PACKET, now)?;
            if word > HEALING_WORDS && !(to_home && to_laptop) {
                unheard.push(word);
            }
        }

        prop_assert!(unheard.is_empty(), "{:?}", unheard);
    }

    #[test]
    fn test_receive_property_old_packets_of_a_fast_clock_silence_nobody(
        secrets in any_two_secrets(),
        places in [any_place(), any_place(), any_place()],
        clock_error in any_clock_error(),
        start in any_start(),
    ) {
        let [mut laptop, mut home] =
            open_two(&secrets, [places[0], places[1]], start)?;
        laptop.ahead = clock_error;
        call(&mut laptop, &mut home, start)?;
        let mut recordings = Vec::new();
        for word in 0..WATCHED_WORDS {
            let time = laptop.time(start + word * WORD_PAUSE);
            let letters =
                laptop.station.send(&home.station, &PACKET, time)?;
            recordings.extend(letters);
        }

        let restarted_at = start + WATCHED_WORDS * WORD_PAUSE;
        [laptop, home] = open_two(
            &secrets,
            [places[0], places[1]],
            restarted_at,
        )?;
        call(&mut laptop, &mut home, restarted_at + MILLISECOND)?;
        let mut unheard = Vec::new();
        for (word, recording) in (1..).zip(&recordings) {
            let now = restarted_at + word * WORD_PAUSE;
            home.hear(&recording.datagram, places[2], now)?;
            if !is_heard(&mut laptop, &mut home, &PACKET, now)? {
                unheard.push(word);
            }
        }

        prop_assert!(unheard.is_empty(), "{:?}", unheard);
    }
}
