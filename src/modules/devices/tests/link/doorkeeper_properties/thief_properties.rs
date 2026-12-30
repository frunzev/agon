use std::collections::BTreeSet;

use agon_modules::devices::{EndpointSecret, SendTime};
use proptest::prelude::*;

use crate::link::doorkeeper_properties::post_town::{
    Gang, HOME, LAPTOP, PostTown,
};
use crate::link::doorkeeper_properties::station::{
    SECOND, any_place, any_start, any_two_secrets,
};
use crate::link::doorkeeper_properties::town_life::{
    Change, PACKET_PAUSE, PACKETS_PER_CALL, any_change, any_gang,
    any_open_home, any_roads, any_translated_home, build_town, live_through,
    require_all_heard,
};

const TOWN_CASES: u32 = 8;
const GANG_CASES: u32 = 4;
const LARGEST_GANG: usize = 64;
const QUIET_PACKETS: SendTime = 40;
const PACKET_COUNT: SendTime = 200;
const MOST_TRIAL_PACKETS: usize = 64;

fn require_talk_survives(
    mut town: PostTown,
    gang: Gang,
    change: Change,
    secrets: &[EndpointSecret; 2],
    start: SendTime,
) -> Result<(), TestCaseError> {
    town.gang = gang;
    let said = live_through(&mut town, change, secrets, start)?;
    require_all_heard(&town, &said)
}

proptest! {
    #![proptest_config(ProptestConfig {
        cases: TOWN_CASES,
        max_shrink_iters: TOWN_CASES,
        ..ProptestConfig::default()
    })]

    #[test]
    fn test_send_packet_property_quicker_strangers_cut_nobody_off(
        secrets in any_two_secrets(),
        laptop_home in any_open_home(),
        home_place in any_place(),
        gang in any_gang(LARGEST_GANG),
        roads in any_roads(),
        change in any_change(any_open_home()),
        start in any_start(),
    ) {
        let town = build_town(&secrets, laptop_home, home_place, roads)?;

        require_talk_survives(town, gang, change, &secrets, start)?;
    }

    #[test]
    fn test_send_packet_property_a_translated_device_outlives_one_stranger(
        secrets in any_two_secrets(),
        laptop_home in any_translated_home(),
        home_place in any_place(),
        gang in any_gang(1),
        roads in any_roads(),
        change in any_change(prop_oneof![
            any_translated_home(),
            any_open_home(),
        ]),
        start in any_start(),
    ) {
        prop_assume!(!change.makes_home_forget_a_slower_clock());
        let town = build_town(&secrets, laptop_home, home_place, roads)?;

        require_talk_survives(town, gang, change, &secrets, start)?;
    }
}

proptest! {
    #![proptest_config(ProptestConfig {
        cases: GANG_CASES,
        max_shrink_iters: GANG_CASES,
        ..ProptestConfig::default()
    })]

    #[test]
    fn test_send_packet_property_a_late_gang_gets_next_to_nothing(
        secrets in any_two_secrets(),
        laptop_home in any_open_home(),
        home_place in any_place(),
        gang in any_gang(LARGEST_GANG),
        roads in any_roads(),
        start in any_start(),
    ) {
        let mut town = build_town(&secrets, laptop_home, home_place, roads)?;
        town.call(LAPTOP, start)?;
        let start = start + SECOND;
        let mut said = BTreeSet::new();

        for packet_number in 0..PACKET_COUNT {
            let now = start + packet_number * PACKET_PAUSE;
            town.deliver_until(now)?;
            if packet_number == QUIET_PACKETS {
                town.gang = gang.clone();
            }
            town.talk(LAPTOP, now)?;
            for _ in 0..PACKETS_PER_CALL {
                town.talk(HOME, now)?;
            }
            said.insert(now);
        }
        town.deliver_until(SendTime::MAX)?;

        require_all_heard(&town, &said)?;
        prop_assert!(
            town.packets_to_gang <= MOST_TRIAL_PACKETS,
            "{}",
            town.packets_to_gang,
        );
        let [laptop, home] = &town.residents;
        let [laptop, home] = [&laptop.station, &home.station];
        prop_assert_eq!(home.knows_way_to(laptop), Some(laptop.place));
        prop_assert_eq!(laptop.knows_way_to(home), Some(home.place));
    }
}
