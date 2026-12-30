use std::collections::BTreeSet;
use std::net::SocketAddr;

use agon_modules::devices::{EndpointSecret, PeerError, SendTime};
use proptest::prelude::*;

use crate::link::doorkeeper_properties::post_town::{
    Gang, HOME, LAPTOP, PostTown, Resident, Roads,
};
use crate::link::doorkeeper_properties::station::{
    MILLISECOND, SECOND, Station, any_place, any_start, any_two_secrets, pair,
};
use crate::link::doorkeeper_properties::town_life::{
    LaptopHome, PACKET_PAUSE, any_open_home, any_translated_home,
    require_all_heard,
};

const TOWN_CASES: u32 = 12;
const PACKET_COUNT: SendTime = 160;
const MOVES_AT: SendTime = 40;
const SETTLED_AT: SendTime = MOVES_AT + 40;
const PACKETS_PER_CALL: SendTime = 10;
const LONGEST_SILENCE: SendTime = 2 * SECOND;

fn any_home() -> impl Strategy<Value = LaptopHome> {
    prop_oneof![any_open_home(), any_translated_home()]
}

fn any_old_homes() -> impl Strategy<Value = Vec<LaptopHome>> {
    prop::collection::vec(any_home(), 1..5)
}

fn build_moving_town(
    secrets: &[EndpointSecret; 2],
    old_homes: &[LaptopHome],
    home_place: SocketAddr,
    delay: SendTime,
) -> Result<PostTown, PeerError> {
    let [first_place, _] = old_homes[0];
    let mut laptop = Station::new(&secrets[LAPTOP], first_place);
    let mut home = Station::new(&secrets[HOME], home_place);
    pair(&mut laptop, &mut home)?;
    let mut laptop = Resident::new(laptop, list_outer_places(old_homes));
    laptop.inner_places = old_homes.iter().map(|[_, inner]| *inner).collect();
    let home = Resident::new(home, vec![home_place]);
    let roads = Roads {
        straight: delay,
        home_to_thief: delay,
        thief_to_laptop: delay,
    };
    Ok(PostTown::new([laptop, home], roads))
}

fn list_outer_places(homes: &[LaptopHome]) -> Vec<SocketAddr> {
    homes.iter().map(|[outer_place, _]| *outer_place).collect()
}

fn live_through_a_move(
    town: &mut PostTown,
    new_home: LaptopHome,
    successor: &Gang,
    start: SendTime,
) -> Result<BTreeSet<SendTime>, PeerError> {
    let mut words_after_move = BTreeSet::new();
    for packet_number in 0..PACKET_COUNT {
        let now = start + packet_number * PACKET_PAUSE;
        town.deliver_until(now)?;
        if packet_number == MOVES_AT {
            let [outer_place, inner_place] = new_home;
            town.residents[LAPTOP]
                .move_behind_translator(outer_place, inner_place);
            town.gang = successor.clone();
        }
        if packet_number == SETTLED_AT {
            town.packets_to_gang = 0;
        }
        if packet_number.is_multiple_of(PACKETS_PER_CALL) {
            town.call(LAPTOP, now)?;
        }
        town.talk(LAPTOP, now)?;
        town.talk(HOME, now)?;
        if packet_number >= MOVES_AT {
            words_after_move.insert(now);
        }
    }
    town.deliver_until(SendTime::MAX)?;
    Ok(words_after_move)
}

fn find_longest_silence(
    town: &PostTown,
    reader: usize,
    said: &BTreeSet<SendTime>,
) -> SendTime {
    let mut silent_since = None;
    let mut longest_silence = 0;
    for said_at in said {
        if town.heard.contains_key(&(reader, *said_at)) {
            silent_since = None;
        } else {
            let since = *silent_since.get_or_insert(*said_at);
            longest_silence = longest_silence.max(said_at - since);
        }
    }
    longest_silence
}

proptest! {
    #![proptest_config(ProptestConfig {
        cases: TOWN_CASES,
        max_shrink_iters: TOWN_CASES,
        ..ProptestConfig::default()
    })]

    #[test]
    fn test_receive_property_who_gets_an_old_place_gets_no_words(
        secrets in any_two_secrets(),
        old_homes in any_old_homes(),
        home_place in any_place(),
        new_home in any_home(),
        forwarding_pause in 0..SECOND,
        delay in 1..80 * MILLISECOND,
        start in any_start(),
    ) {
        let mut town =
            build_moving_town(&secrets, &old_homes, home_place, delay)?;
        let successor = Gang {
            places: list_outer_places(&old_homes),
            forwarding_pause: Some(forwarding_pause),
            ..Gang::default()
        };

        let said =
            live_through_a_move(&mut town, new_home, &successor, start)?;

        prop_assert_eq!(town.packets_to_gang, 0);
        let settled_at = start + SETTLED_AT * PACKET_PAUSE;
        let settled_words = said.range(settled_at..).copied().collect();
        require_all_heard(&town, &settled_words)?;
    }

    #[test]
    fn test_receive_property_a_move_silences_nobody_for_long(
        secrets in any_two_secrets(),
        old_homes in any_old_homes(),
        home_place in any_place(),
        new_home in any_home(),
        delay in 1..150 * MILLISECOND,
        start in any_start(),
    ) {
        let mut town =
            build_moving_town(&secrets, &old_homes, home_place, delay)?;

        let said = live_through_a_move(
            &mut town,
            new_home,
            &Gang::default(),
            start,
        )?;

        for reader in [LAPTOP, HOME] {
            let silence = find_longest_silence(&town, reader, &said);
            prop_assert!(silence <= LONGEST_SILENCE, "{}", silence);
        }
    }
}
