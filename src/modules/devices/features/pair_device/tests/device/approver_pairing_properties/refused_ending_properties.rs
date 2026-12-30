use proptest::prelude::*;
use serde_json::{Value, json};

use crate::pair_device::device::approver_pairing_properties::desk_cases::check_joined_pairings;
use crate::support::approver_pairing_properties::approver_desk::{
    DESK_CASES, NOT_STARTED_HERE, REJECTED_STATE, read_join_state,
    read_request, refusing_endings,
};
use crate::support::approver_pairing_properties::meddling_server::{
    EndingAnswer, REFUSED_ENDING_MESSAGE,
};
use crate::support::property_failure::fail;

const MOST_READS: usize = 2;
const MOST_REFUSALS: usize = 2;

#[test]
fn test_end_pairing_property_a_refused_ending_forgets_the_code() {
    let refusals = (refusing_endings(), 0..=MOST_READS);

    check_joined_pairings(
        DESK_CASES,
        &refusals,
        |desk, joined, (ending, reads_before)| {
            let code = &joined.code;
            for _ in 0..reads_before {
                read_request(&desk.approver, code).map_err(fail)?;
            }

            desk.server.answer_endings(EndingAnswer::Refused);
            let refused = desk.end(&desk.approver, ending, code);
            desk.reset_meddling();
            let read_after = read_request(&desk.approver, code);
            let approved_after = desk.approve(&desk.approver, code);

            let refusal = refused.err().unwrap_or_default();
            prop_assert!(
                refusal.contains(REFUSED_ENDING_MESSAGE),
                "{}",
                refusal
            );
            prop_assert_eq!(read_after, Err(NOT_STARTED_HERE.to_owned()));
            prop_assert_eq!(approved_after, Err(NOT_STARTED_HERE.to_owned()));
            Ok(())
        },
    );
}

#[test]
fn test_end_pairing_property_a_refused_ending_can_be_retried() {
    let refusals = (refusing_endings(), 1..=MOST_REFUSALS);

    check_joined_pairings(
        DESK_CASES,
        &refusals,
        |desk, joined, (ending, refusal_count)| {
            desk.server.answer_endings(EndingAnswer::Refused);
            for _ in 0..refusal_count {
                let refused = desk.end(&desk.approver, ending, &joined.code);
                prop_assert!(refused.is_err(), "{:?}", refused);
            }
            desk.reset_meddling();
            let retried = desk.end(&desk.approver, ending, &joined.code);
            let join_state = read_join_state(&joined.joiner).map_err(fail)?;

            prop_assert_eq!(retried, Ok(Value::Null));
            prop_assert_eq!(join_state, json!(REJECTED_STATE));
            Ok(())
        },
    );
}
