use std::net::SocketAddr;

use orchestration_p2p::doorkeeper::Arrival;
use orchestration_p2p::endpoint_secret::EndpointSecret;
use orchestration_p2p::peer_error::PeerError;
use orchestration_p2p::sealed_datagram::SendTime;
use proptest::prelude::*;
use proptest::sample::Index;

use crate::clocked::{Clocked, call, is_heard, open_two};
use crate::station::{
    MINUTE, SECOND, STATION_CASES, Station, any_packet, any_place, any_start,
    any_two_secrets, exchange_letters, link, open_stations, pair,
    take_letters, two_stations,
};

const LONGEST_CLOCK_ERROR: SendTime = 4 * MINUTE;
const COPY_LIMIT: SendTime = SECOND;
const QUESTION_PAUSE: SendTime = SECOND / 2;
const MOST_QUESTIONS_AT_ONCE: usize = 6;
const MOST_QUESTIONS_PER_SECOND: usize = 16;
const MOST_HELD_GREETINGS: usize = 40;

fn any_recorded_places() -> impl Strategy<Value = [SocketAddr; 3]> {
    [any_place(), any_place(), any_place()].prop_filter(
        "a recording is replayed from another place",
        |[recorded_place, _, replay_place]| replay_place != recorded_place,
    )
}

fn open_recorded(
    secrets: &[EndpointSecret; 2],
    places: &[SocketAddr; 3],
) -> Result<[Station; 2], PeerError> {
    let [laptop_place, home_place, _] = *places;
    open_stations(secrets, [laptop_place, home_place], SendTime::MIN)
}

fn reopen(
    secret: &EndpointSecret,
    place: SocketAddr,
    other: &Station,
    now: SendTime,
) -> Result<Station, PeerError> {
    let mut station = Station::open_at(secret, place, now);
    station.doorkeeper.remember(&other.address)?;
    Ok(station)
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(STATION_CASES))]

    #[test]
    fn test_new_property_nothing_from_before_opening_is_answered(
        secrets in any_two_secrets(),
        places in any_recorded_places(),
        packet in any_packet(),
        records_greeting in any::<bool>(),
        is_removed_instead in any::<bool>(),
        waiting in 1..MINUTE,
        earlier_error in 0..LONGEST_CLOCK_ERROR,
        start in any_start(),
    ) {
        let [mut laptop, mut home] = open_recorded(&secrets, &places)?;
        home.hear(&[], places[2], start + earlier_error)?;
        link(&mut laptop, &mut home, start)?;
        let recorded_at = start + SECOND;
        let recorded = if records_greeting {
            laptop.greet(&home, recorded_at)?
        } else {
            laptop.send_last(&home, &packet, recorded_at)?
        };

        let now = recorded_at + waiting;
        if is_removed_instead {
            home.doorkeeper.know_only(&[], now)?;
            home.doorkeeper.remember(&laptop.address)?;
        } else {
            home = reopen(&secrets[1], places[1], &laptop, now)?;
        }

        let of_stranger = home.hear(&recorded.datagram, places[2], now)?;
        let of_laptop = home.hear(&recorded.datagram, laptop.place, now)?;
        prop_assert_eq!(of_stranger, Arrival::Ignored);
        for letter in take_letters(of_laptop) {
            prop_assert_eq!(letter.route.remote, laptop.place);
        }

        let later = now + QUESTION_PAUSE;
        link(&mut laptop, &mut home, later)?;
        prop_assert_eq!(home.knows_way_to(&laptop), Some(laptop.place));
        let copied_later = home.hear(&recorded.datagram, places[2], later)?;
        prop_assert_eq!(copied_later, Arrival::Ignored);
    }

    #[test]
    fn test_receive_property_no_recording_is_answered_whatever_the_clock_did(
        secrets in any_two_secrets(),
        places in any_recorded_places(),
        packet in any_packet(),
        recorded_kinds in prop::collection::vec(any::<bool>(), 1..5),
        replays in prop::collection::vec(
            (any::<Index>(), 1..20 * SECOND),
            1..20,
        ),
        clock_error in 0..LONGEST_CLOCK_ERROR,
        reader_error in 0..LONGEST_CLOCK_ERROR,
        start in any_start(),
    ) {
        let [mut laptop, mut home] = open_recorded(&secrets, &places)?;
        link(&mut laptop, &mut home, start)?;
        let mut recordings = Vec::new();
        let mut now = start + SECOND;
        for records_greeting in recorded_kinds {
            now += SECOND;
            let wrong_time = now + clock_error;
            let recorded = if records_greeting {
                laptop.greet(&home, wrong_time)?
            } else {
                laptop.send_last(&home, &packet, wrong_time)?
            };
            let heard_at = now + reader_error;
            home.hear(&recorded.datagram, laptop.place, heard_at)?;
            recordings.push(recorded.datagram);
        }
        let mut laptop = reopen(&secrets[0], places[0], &home, now)?;
        link(&mut laptop, &mut home, now + QUESTION_PAUSE)?;
        now += QUESTION_PAUSE + COPY_LIMIT;

        for (position, pause) in replays {
            now += pause;
            let recording = &recordings[position.index(recordings.len())];
            let copied = home.hear(recording, places[2], now)?;
            prop_assert_eq!(take_letters(copied), vec![]);

            let greeting = laptop.greet(&home, now)?;
            let heard = home.hear(&greeting.datagram, laptop.place, now)?;
            let answers = take_letters(heard);
            prop_assert!(!answers.is_empty());
            exchange_letters(&mut home, &mut laptop, answers, now)?;
        }
    }

    #[test]
    fn test_receive_property_a_corrected_clock_is_forgiven_at_once(
        secrets in any_two_secrets(),
        places in [any_place(), any_place(), any_place()],
        stranger_place in any_place(),
        packet in any_packet(),
        clock_error in 0..LONGEST_CLOCK_ERROR,
        start in any_start(),
    ) {
        let at_first = [places[0], places[1]];
        let [mut laptop, mut home] = open_two(&secrets, at_first, 0)?;
        laptop.ahead = clock_error;
        call(&mut laptop, &mut home, start)?;
        let wrong_time = laptop.time(start);
        let words = laptop.station.send(&home.station, &packet, wrong_time);
        let letter = words?.remove(0);
        home.hear(&letter.datagram, places[0], start)?;
        let mut home = home.station;

        let now = start + SECOND;
        let mut laptop = reopen(&secrets[0], places[2], &home, now)?;
        link(&mut laptop, &mut home, now)?;
        home.hear(&letter.datagram, stranger_place, now)?;

        let letter = laptop.send(&home, &packet, now)?.remove(0);
        let heard = home.hear(&letter.datagram, laptop.place, now)?;
        prop_assert_eq!(home.knows_way_to(&laptop), Some(laptop.place));
        let is_heard = matches!(heard, Arrival::Packet { .. });
        prop_assert!(is_heard);
    }

    #[test]
    fn test_receive_property_a_slow_clock_is_no_hindrance_once_greeted(
        secrets in any_two_secrets(),
        places in [any_place(), any_place()],
        packet in any_packet(),
        clock_error in 0..LONGEST_CLOCK_ERROR,
        start in any_start(),
    ) {
        let mut laptop = Station::new(&secrets[0], places[0]);
        let mut home = Station::open_at(&secrets[1], places[1], start);
        pair(&mut laptop, &mut home)?;
        let mut home = Clocked::right(home);
        let mut laptop = Clocked::right(laptop);
        laptop.behind = clock_error;

        prop_assert!(call(&mut home, &mut laptop, start)?);

        let now = start + 1;
        prop_assert!(is_heard(&mut laptop, &mut home, &packet, now)?);
        prop_assert!(is_heard(&mut home, &mut laptop, &packet, now)?);
    }

    #[test]
    fn test_receive_property_copies_from_everywhere_get_few_questions(
        (mut laptop, mut home) in two_stations(),
        copy_places in prop::collection::btree_set(any_place(), 1..60),
        packet in any_packet(),
        records_greeting in any::<bool>(),
        start in any_start(),
    ) {
        pair(&mut laptop, &mut home)?;
        link(&mut laptop, &mut home, start)?;
        let now = start + SECOND;
        let recorded = if records_greeting {
            laptop.greet(&home, now)?
        } else {
            laptop.send_last(&home, &packet, now)?
        };

        let mut letter_count = 0;
        for place in copy_places {
            let arrival = home.hear(&recorded.datagram, place, now)?;
            letter_count += take_letters(arrival).len();
        }

        prop_assert!(letter_count <= MOST_QUESTIONS_AT_ONCE);
    }

    #[test]
    fn test_receive_property_a_greeting_held_back_is_worth_one_letter(
        secrets in any_two_secrets(),
        places in [any_place(), any_place()],
        stranger_places in prop::collection::btree_set(
            any_place(),
            MOST_HELD_GREETINGS,
        ),
        held_count in 1..=MOST_HELD_GREETINGS,
        clock_error in 0..LONGEST_CLOCK_ERROR,
        is_home_restarted in any::<bool>(),
        comes_from_old_place in any::<bool>(),
        waiting in 40 * SECOND..4 * MINUTE,
        pause in 0..SECOND,
        start in any_start(),
    ) {
        prop_assume!(!stranger_places.contains(&places[0]));
        let [mut laptop, mut home] = open_two(&secrets, places, start)?;
        laptop.ahead = clock_error;
        call(&mut laptop, &mut home, start + SECOND)?;
        let mut held_back = Vec::new();
        for call_number in 0..held_count {
            let time = start + 2 * SECOND
                + call_number as SendTime * QUESTION_PAUSE;
            let time = laptop.time(time);
            held_back.push(laptop.station.greet(&home.station, time)?);
        }

        let mut now = start + waiting;
        if is_home_restarted {
            let laptop = &laptop.station;
            home.station = reopen(&secrets[1], places[1], laptop, now)?;
        }
        let mut letters_by_time = Vec::new();
        for (greeting, stranger_place) in
            held_back.iter().zip(stranger_places)
        {
            now += pause;
            let from = if comes_from_old_place {
                places[0]
            } else {
                stranger_place
            };
            let arrival = home.hear(&greeting.datagram, from, now)?;
            let letters = take_letters(arrival);
            let sent: usize =
                letters.iter().map(|letter| letter.datagram.len()).sum();
            prop_assert!(letters.len() <= 1);
            prop_assert!(sent <= greeting.datagram.len());
            letters_by_time.extend(vec![now; letters.len()]);
        }

        let busiest_second = letters_by_time.iter().map(|first| {
            let is_near = |time: &&SendTime| {
                (*first..*first + SECOND).contains(*time)
            };
            letters_by_time.iter().filter(is_near).count()
        });
        let most_letters = busiest_second.max().unwrap_or_default();
        prop_assert!(most_letters <= MOST_QUESTIONS_PER_SECOND);
    }
}
