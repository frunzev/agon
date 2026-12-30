use proptest::prelude::*;
use serde_json::Value;

use crate::pair_device::device::approver_pairing_properties::desk_cases::{
    check_joined_pairings, check_on_desk,
};
use crate::support::approver_pairing_properties::approver_desk::{
    ApproverDesk, DESK_CASES, PairingEnding, pairing_endings, read_join_state,
    read_request, start_pairing,
};
use crate::support::approver_pairing_properties::at_once::run_at_once;
use crate::support::property_failure::fail;

const NOBODY_JOINED: &str = "nobody has entered the pairing code yet";
const FEWEST_THREADS: usize = 2;
const MOST_THREADS: usize = 4;

#[test]
fn test_end_pairing_property_an_ending_reaches_the_joiner() {
    check_joined_pairings(
        DESK_CASES,
        &pairing_endings(),
        |desk, joined, ending| {
            read_request(&desk.approver, &joined.code).map_err(fail)?;

            let observed =
                desk.end_and_observe(ending, joined).map_err(fail)?;

            prop_assert_eq!(observed.ended, Ok(Value::Null));
            prop_assert_eq!(observed.join_state, ending.expected_join_state());
            Ok(())
        },
    );
}

#[test]
fn test_end_pairing_property_a_second_ending_changes_nothing() {
    let ending_pairs = (pairing_endings(), pairing_endings());

    check_joined_pairings(
        DESK_CASES,
        &ending_pairs,
        |desk, joined, (ending, second_ending)| {
            read_request(&desk.approver, &joined.code).map_err(fail)?;
            desk.end(&desk.approver, ending, &joined.code)
                .map_err(fail)?;

            let observed =
                desk.end_and_observe(second_ending, joined).map_err(fail)?;

            let ended_again = observed.ended;
            prop_assert!(ended_again.is_err(), "{:?}", ended_again);
            prop_assert_eq!(observed.join_state, ending.expected_join_state());
            Ok(())
        },
    );
}

#[test]
fn test_end_pairing_property_endings_at_once_end_it_once() {
    let endings_at_once = (pairing_endings(), FEWEST_THREADS..=MOST_THREADS);

    check_joined_pairings(
        DESK_CASES,
        &endings_at_once,
        |desk, joined, (ending, thread_count)| {
            read_request(&desk.approver, &joined.code).map_err(fail)?;

            let ending_task =
                || desk.end(&desk.approver, ending, &joined.code);
            let endings = run_at_once(thread_count, &ending_task);
            let join_state = read_join_state(&joined.joiner).map_err(fail)?;

            let finished_count =
                endings.iter().filter(|ended| ended.is_ok()).count();
            prop_assert_eq!(finished_count, 1, "{:?}", endings);
            prop_assert_eq!(join_state, ending.expected_join_state());
            Ok(())
        },
    );
}

#[test]
fn test_end_pairing_property_only_a_refusal_ends_a_code_nobody_joined() {
    check_on_desk(DESK_CASES, &pairing_endings(), |desk, ending| {
        let session = start_pairing(&desk.approver).map_err(fail)?;
        let code = session["code"].clone();

        let ended = desk.end(&desk.approver, ending, &code);
        let read_after_ending = read_request(&desk.approver, &code);

        match ending {
            PairingEnding::Approve => {
                prop_assert_eq!(ended, Err(NOBODY_JOINED.to_owned()));
                let still_waiting = read_after_ending.map_err(fail)?;
                prop_assert_eq!(&still_waiting["joining"], &Value::Null);
            }
            PairingEnding::Cancel | PairingEnding::Reject => {
                prop_assert_eq!(ended, Ok(Value::Null));
                prop_assert!(read_after_ending.is_err());
            }
        }
        Ok(())
    });
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(DESK_CASES))]

    #[test]
    fn test_end_pairing_property_a_device_without_links_can_end(
        ending in pairing_endings(),
    ) {
        let desk = ApproverDesk::open_bare().map_err(fail)?;
        let joined = desk.start_and_join().map_err(fail)?;
        read_request(&desk.approver, &joined.code).map_err(fail)?;

        let observed =
            desk.end_and_observe(ending, &joined).map_err(fail)?;

        prop_assert_eq!(observed.ended, Ok(Value::Null));
        prop_assert_eq!(observed.join_state, ending.expected_join_state());
    }
}
