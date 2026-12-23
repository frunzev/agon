use proptest::prelude::*;
use proptest::test_runner::TestCaseResult;
use serde_json::{Value, json};

use crate::rendezvous_pairing_properties::approver_desk::{
    ApproverDesk, JoinedPairing, NOT_STARTED_HERE, PairingEnding,
    REJECTED_STATE, read_approver_words, read_join_state, read_joiner_words,
    read_request,
};
use crate::rendezvous_pairing_properties::meddling_server::{
    EndingAnswer, REFUSED_ENDING_MESSAGE,
};
use crate::support::test_device::fail;

pub fn check_refused_ending_forgets_the_code(
    desk: &ApproverDesk,
    joined: &JoinedPairing,
    ending: PairingEnding,
    reads_before: usize,
) -> TestCaseResult {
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
    prop_assert!(refusal.contains(REFUSED_ENDING_MESSAGE), "{}", refusal);
    prop_assert_eq!(read_after, Err(NOT_STARTED_HERE.to_owned()));
    prop_assert_eq!(approved_after, Err(NOT_STARTED_HERE.to_owned()));
    Ok(())
}

pub fn check_refused_ending_keeps_the_other(
    desk: &ApproverDesk,
    ending: PairingEnding,
    refused_position: usize,
) -> Result<JoinedPairing, TestCaseError> {
    let older = desk.start_and_join().map_err(fail)?;
    let newer = desk.start_and_join().map_err(fail)?;
    let mut pairings = vec![older, newer];
    let refused = pairings.remove(refused_position);
    let kept = pairings.remove(0);

    desk.server.answer_endings(EndingAnswer::Refused);
    let ended = desk.end(&desk.approver, ending, &refused.code);
    desk.reset_meddling();
    let kept_words =
        read_approver_words(&desk.approver, &kept.code).map_err(fail)?;
    let joiner_words = read_joiner_words(&kept.joiner).map_err(fail)?;

    prop_assert!(ended.is_err(), "{:?}", ended);
    prop_assert_eq!(kept_words, joiner_words);
    Ok(kept)
}

pub fn check_refused_ending_can_be_retried(
    desk: &ApproverDesk,
    joined: &JoinedPairing,
    ending: PairingEnding,
    refusal_count: usize,
) -> TestCaseResult {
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
}
