use std::time::{Duration, Instant};

use orchestration_node::code_rendezvous::RECORD_BOARD_WAIT_LIMIT;
use proptest::prelude::*;
use serde_json::Value;

use crate::node_leftover_properties::slow_board::{
    SilentBoardDevice, check_on_silent_desk,
};
use crate::rendezvous_pairing_properties::approver_desk::{
    ApproverDesk, JoinedPairing, PairingEnding, pairing_endings,
    read_approver_words, read_join_state,
};
use crate::rendezvous_pairing_properties::at_once::CommandOutcome;
use crate::support::test_device::fail;

const SILENT_CASES: u32 = 1;
const SERVER_ANSWER_ALLOWANCE: Duration = Duration::from_secs(3);

#[derive(Debug)]
struct TimedEnding {
    ended: CommandOutcome,
    waited: Duration,
}

fn longest_fair_ending() -> Duration {
    RECORD_BOARD_WAIT_LIMIT + SERVER_ANSWER_ALLOWANCE
}

fn join_and_read_words(
    desk: &ApproverDesk<SilentBoardDevice>,
) -> Result<JoinedPairing, TestCaseError> {
    let joined = desk.start_and_join().map_err(fail)?;
    read_approver_words(&desk.approver, &joined.code).map_err(fail)?;
    Ok(joined)
}

fn end_and_time(
    desk: &ApproverDesk<SilentBoardDevice>,
    ending: PairingEnding,
    code: &Value,
) -> TimedEnding {
    let started_at = Instant::now();
    let ended = desk.end(&desk.approver, ending, code);
    let waited = started_at.elapsed();
    TimedEnding { ended, waited }
}

#[test]
fn test_withdraw_when_published_property_every_ending_answers_in_time() {
    check_on_silent_desk(
        SILENT_CASES,
        &pairing_endings(),
        |silent, ending| {
            let desk = &silent.desk;
            let joined = join_and_read_words(desk)?;
            let code = &joined.code;

            let timed = end_and_time(desk, ending, code);
            let join_state = read_join_state(&joined.joiner).map_err(fail)?;

            prop_assert_eq!(timed.ended, Ok(Value::Null));
            let waited = timed.waited;
            prop_assert!(waited < longest_fair_ending(), "{:?}", waited);
            prop_assert_eq!(join_state, ending.expected_join_state());
            Ok(())
        },
    );
}
