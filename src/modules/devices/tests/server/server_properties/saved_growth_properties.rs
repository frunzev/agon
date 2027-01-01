use agon_modules::devices::{
    MOST_ADDED_BYTES_A_DAY, SavedGrowth, StoredState,
};
use agon_shared::answering::ServerError;
use agon_shared::changes::Change;
use agon_shared::encryption::DeviceIdentity;
use agon_shared::ids::DeviceId;
use chrono::{DateTime, TimeDelta, Utc};
use proptest::collection::vec;
use proptest::prelude::*;

use crate::support::server_properties::fixtures::{
    create_account, identity_from_seed,
};
use crate::support::server_properties::saved_state::read_state;
use crate::support::server_properties::test_client::{TestServer, block_on};

const DEVICE_COUNT: u8 = 3;
const FIRST_SEED: u8 = 60;
const MOST_CHANGES: usize = 40;
const LARGEST_CHANGE: usize = MOST_ADDED_BYTES_A_DAY / 3;
const LONGEST_PAUSE_MINUTES: i64 = 300;
const SERVER_CASES: u32 = 1;

#[derive(Clone, Copy, Debug)]
struct Addition {
    device_number: u8,
    bytes: usize,
    pause_minutes: i64,
}

#[derive(Clone, Copy, Debug)]
struct Accepted {
    addition: Addition,
    at: DateTime<Utc>,
}

fn any_addition() -> impl Strategy<Value = Addition> {
    (0..DEVICE_COUNT, 0..LARGEST_CHANGE, 0..LONGEST_PAUSE_MINUTES).prop_map(
        |(device_number, bytes, pause_minutes)| Addition {
            device_number,
            bytes,
            pause_minutes,
        },
    )
}

fn device_number(number: u8) -> DeviceIdentity {
    identity_from_seed(FIRST_SEED + number)
}

fn sum_since(
    accepted: &[Accepted],
    device_number: u8,
    since: DateTime<Utc>,
) -> usize {
    accepted
        .iter()
        .filter(|earlier| earlier.addition.device_number == device_number)
        .filter(|earlier| earlier.at > since)
        .map(|earlier| earlier.addition.bytes)
        .sum()
}

fn write_text(
    test: &TestServer,
    writer_id: &DeviceId,
    length: usize,
) -> Result<(), ServerError> {
    test.server
        .apply(writer_id, |state: &mut StoredState, _now| {
            for device in state.devices.values_mut() {
                if device.id == *writer_id {
                    device.name = "a".repeat(length);
                }
            }
            Ok(Change::saved_without_record(()))
        })
}

proptest! {
    #[test]
    fn test_allow_property_each_device_adds_a_limited_amount_a_day(
        additions in vec(any_addition(), 1..MOST_CHANGES),
    ) {
        let mut growth = SavedGrowth::starting_at(0);
        let mut saved_bytes = 0;
        let mut now = DateTime::<Utc>::UNIX_EPOCH;
        let mut accepted: Vec<Accepted> = Vec::new();
        for addition in additions {
            now += TimeDelta::minutes(addition.pause_minutes);
            let number = addition.device_number;
            let device_id = device_number(number).device_id();

            let next_bytes = saved_bytes + addition.bytes;
            let allowed = growth.allow(&device_id, next_bytes, now);
            let allowed_again = growth.allow(&device_id, next_bytes, now);
            prop_assert_eq!(allowed.is_ok(), allowed_again.is_ok());

            let a_day_ago = now - TimeDelta::days(1);
            let almost_a_day_ago = a_day_ago + TimeDelta::hours(1);
            let surely_counted =
                sum_since(&accepted, number, almost_a_day_ago);
            let possibly_counted = sum_since(&accepted, number, a_day_ago);
            if allowed.is_ok() {
                let added = surely_counted + addition.bytes;
                prop_assert!(added <= MOST_ADDED_BYTES_A_DAY);
                saved_bytes = next_bytes;
                growth.note_saved(saved_bytes, Some((&device_id, now)));
                accepted.push(Accepted { addition, at: now });
            } else {
                let added = possibly_counted + addition.bytes;
                prop_assert!(added > MOST_ADDED_BYTES_A_DAY);
            }
        }
    }

    #[test]
    fn test_allow_property_a_change_that_adds_nothing_always_passes(
        saved_bytes in 0..usize::MAX,
        smaller_by in 0..usize::MAX,
    ) {
        let growth = SavedGrowth::starting_at(saved_bytes);
        let device_id = device_number(0).device_id();
        let next_bytes = saved_bytes.saturating_sub(smaller_by);

        let allowed =
            growth.allow(&device_id, next_bytes, DateTime::UNIX_EPOCH);

        prop_assert!(allowed.is_ok());
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(SERVER_CASES))]

    #[test]
    fn test_apply_property_a_refused_addition_changes_nothing(
        beyond in 1..1_000_usize,
        allowed in 1..1_000_usize,
    ) {
        let test = TestServer::start();
        let account = block_on(create_account(&test));
        let owner_id = account.owner.device_id();
        let before = read_state(&test);

        let refused =
            write_text(&test, &owner_id, MOST_ADDED_BYTES_A_DAY + beyond);
        let after_refusal = read_state(&test);
        let accepted = write_text(&test, &owner_id, allowed);

        prop_assert!(matches!(refused, Err(ServerError::Conflict(_))));
        prop_assert_eq!(after_refusal, before);
        prop_assert!(accepted.is_ok());
        let after = read_state(&test);
        prop_assert_eq!(after.devices[&owner_id].name.len(), allowed);
    }
}
