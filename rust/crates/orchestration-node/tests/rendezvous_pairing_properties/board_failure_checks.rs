use std::sync::Mutex;

use orchestration_node::node_configuration::PeerRelayChoice;
use proptest::prelude::*;
use serde_json::{Value, json};

use crate::rendezvous_pairing_properties::approver_desk::{
    APPROVED_STATE, ApproverDesk, JoinedPairing, PairingEnding,
    read_approver_words, read_join_state, read_joiner_words,
    read_status_problem, start_pairing,
};
use crate::rendezvous_pairing_properties::at_once::run_at_once;
use crate::rendezvous_pairing_properties::command_device::CommandDevice;
use crate::support::test_device::fail;

pub const RENDEZVOUS_PROBLEM_START: &str =
    "the code could not be published or looked up: ";

#[derive(Debug)]
pub struct StartedPairingProblems {
    pub reply_problem: String,
    pub status_problem: Value,
}

pub fn read_reply_problem(session: &Value) -> String {
    let reply_problem = session["rendezvous_problem"].as_str();
    reply_problem.unwrap_or_default().to_owned()
}

pub fn start_pairing_and_read_problems(
    approver: &dyn CommandDevice,
) -> Result<StartedPairingProblems, String> {
    let session = start_pairing(approver)?;
    let status_problem = read_status_problem(approver)?;
    Ok(StartedPairingProblems {
        reply_problem: read_reply_problem(&session),
        status_problem,
    })
}

pub fn check_word_reads_withdraw_quietly<Approver: CommandDevice>(
    desk: &ApproverDesk<Approver>,
    joined: &JoinedPairing,
    read_count: usize,
) -> Result<(), TestCaseError> {
    for _ in 0..read_count {
        let approver_words =
            read_approver_words(&desk.approver, &joined.code).map_err(fail)?;
        let joiner_words = read_joiner_words(&joined.joiner).map_err(fail)?;
        let status_problem =
            read_status_problem(&desk.approver).map_err(fail)?;

        prop_assert_eq!(approver_words, joiner_words);
        prop_assert_eq!(status_problem, Value::Null);
    }
    Ok(())
}

pub fn check_cancels_at_once_clear_the_failure(
    peer_relay: PeerRelayChoice,
    code_count: usize,
) -> Result<(), TestCaseError> {
    let desk = ApproverDesk::open_bare(peer_relay).map_err(fail)?;
    let mut codes = Vec::new();
    for _ in 0..code_count {
        let session = start_pairing(&desk.approver).map_err(fail)?;
        codes.push(session["code"].clone());
    }

    let codes_left = Mutex::new(codes);
    let cancelling = || desk.end_next(&codes_left, PairingEnding::Cancel);
    let cancelled = run_at_once(code_count, &cancelling);
    let status_problem = read_status_problem(&desk.approver).map_err(fail)?;

    for cancel_outcome in cancelled {
        prop_assert_eq!(cancel_outcome, Ok(Value::Null));
    }
    prop_assert_eq!(status_problem, Value::Null);
    Ok(())
}

pub fn check_approval_after_word_reads<Approver: CommandDevice>(
    desk: &ApproverDesk<Approver>,
    joined: &JoinedPairing,
    reads_before_approval: usize,
) -> Result<(), TestCaseError> {
    let code = &joined.session["code"];

    let mut approver_words = Value::Null;
    for _ in 0..reads_before_approval {
        approver_words =
            read_approver_words(&desk.approver, code).map_err(fail)?;
    }
    let joiner_words = read_joiner_words(&joined.joiner).map_err(fail)?;
    let approved = desk.approve(&desk.approver, code);
    let join_state = read_join_state(&joined.joiner).map_err(fail)?;

    prop_assert_eq!(approver_words, joiner_words);
    prop_assert_eq!(approved, Ok(Value::Null));
    prop_assert_eq!(join_state, json!(APPROVED_STATE));
    Ok(())
}
