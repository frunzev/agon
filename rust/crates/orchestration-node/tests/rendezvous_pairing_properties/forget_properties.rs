use proptest::prelude::*;
use serde_json::{Value, json};

use crate::rendezvous_pairing_properties::approver_desk::{
    DESK_CASES, NOT_STARTED_HERE, WAITING_STATE, pairing_endings,
    read_approver_words, read_join_state, read_joiner_words, read_request,
};
use crate::rendezvous_pairing_properties::desk_cases::{
    check_joined_pairings, check_on_desk,
};
use crate::rendezvous_pairing_properties::meddling_server::{
    EndingAnswer, REFUSED_ENDING_MESSAGE,
};
use crate::support::test_device::fail;

#[test]
fn test_forget_property_an_ended_pairing_no_longer_shows_words() {
    check_joined_pairings(
        DESK_CASES,
        &pairing_endings(),
        |desk, joined, ending| {
            read_request(&desk.approver, &joined.code).map_err(fail)?;

            desk.server.answer_endings(EndingAnswer::Swallowed);
            let ended = desk.end(&desk.approver, ending, &joined.code);
            let read_after_ending = read_request(&desk.approver, &joined.code);

            prop_assert_eq!(ended, Ok(Value::Null));
            prop_assert_eq!(
                read_after_ending,
                Err(NOT_STARTED_HERE.to_owned())
            );
            Ok(())
        },
    );
}

#[test]
fn test_forget_property_an_ended_pairing_can_no_longer_be_approved() {
    check_joined_pairings(
        DESK_CASES,
        &pairing_endings(),
        |desk, joined, ending| {
            desk.server.answer_endings(EndingAnswer::Swallowed);
            desk.end(&desk.approver, ending, &joined.code)
                .map_err(fail)?;
            desk.server.answer_endings(EndingAnswer::Forwarded);
            let approved_after_ending =
                desk.approve(&desk.approver, &joined.code);
            let join_state = read_join_state(&joined.joiner).map_err(fail)?;

            prop_assert_eq!(
                approved_after_ending,
                Err(NOT_STARTED_HERE.to_owned())
            );
            prop_assert_eq!(join_state, json!(WAITING_STATE));
            Ok(())
        },
    );
}

#[test]
fn test_forget_property_ending_one_code_keeps_the_others() {
    check_on_desk(DESK_CASES, &pairing_endings(), |desk, ending| {
        let ended_pairing = desk.start_and_join().map_err(fail)?;
        let kept_pairing = desk.start_and_join().map_err(fail)?;

        desk.server.answer_endings(EndingAnswer::Swallowed);
        desk.end(&desk.approver, ending, &ended_pairing.code)
            .map_err(fail)?;
        desk.reset_meddling();
        let kept_words =
            read_approver_words(&desk.approver, &kept_pairing.code)
                .map_err(fail)?;
        let joiner_words =
            read_joiner_words(&kept_pairing.joiner).map_err(fail)?;

        prop_assert_eq!(kept_words, joiner_words);
        Ok(())
    });
}

const MOST_REFUSALS: usize = 2;

#[test]
fn test_forget_property_a_refused_approval_keeps_the_pairing() {
    check_joined_pairings(
        DESK_CASES,
        &(1..=MOST_REFUSALS),
        |desk, joined, refusal_count| {
            desk.server.answer_endings(EndingAnswer::Refused);
            let mut refusals = Vec::new();
            for _ in 0..refusal_count {
                refusals.push(desk.approve(&desk.approver, &joined.code));
            }
            desk.reset_meddling();
            let approver_words =
                read_approver_words(&desk.approver, &joined.code)
                    .map_err(fail)?;
            let joiner_words =
                read_joiner_words(&joined.joiner).map_err(fail)?;
            let approved_for_real = desk.approve(&desk.approver, &joined.code);

            for refused in refusals {
                let refusal = refused.err().unwrap_or_default();
                prop_assert!(
                    refusal.contains(REFUSED_ENDING_MESSAGE),
                    "{}",
                    refusal
                );
            }
            prop_assert_eq!(approver_words, joiner_words);
            prop_assert_eq!(approved_for_real, Ok(Value::Null));
            Ok(())
        },
    );
}
