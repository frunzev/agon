use proptest::prelude::*;
use serde_json::Value;

use crate::rendezvous_pairing_properties::approver_desk::{
    DESK_CASES, pairing_endings, read_request,
};
use crate::rendezvous_pairing_properties::board_failure_checks::check_word_reads_withdraw_quietly;
use crate::rendezvous_pairing_properties::desk_cases::check_joined_pairings;
use crate::support::test_device::fail;

const MOST_READS: usize = 4;

#[test]
fn test_take_property_withdrawing_unpublished_codes_records_nothing() {
    check_joined_pairings(
        DESK_CASES,
        &pairing_endings(),
        |desk, joined, ending| {
            read_request(&desk.approver, &joined.code).map_err(fail)?;

            let observed =
                desk.end_and_observe(ending, joined).map_err(fail)?;

            prop_assert_eq!(observed.ended, Ok(Value::Null));
            prop_assert_eq!(observed.status_problem, Value::Null);
            prop_assert_eq!(observed.join_state, ending.expected_join_state());
            Ok(())
        },
    );
}

#[test]
fn test_take_property_reading_a_joined_request_withdraws_quietly() {
    check_joined_pairings(
        DESK_CASES,
        &(1..=MOST_READS),
        |desk, joined, read_count| {
            check_word_reads_withdraw_quietly(desk, joined, read_count)
        },
    );
}

#[test]
fn test_take_property_a_second_ending_changes_nothing_here() {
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
            prop_assert_eq!(observed.status_problem, Value::Null);
            prop_assert_eq!(observed.join_state, ending.expected_join_state());
            Ok(())
        },
    );
}
