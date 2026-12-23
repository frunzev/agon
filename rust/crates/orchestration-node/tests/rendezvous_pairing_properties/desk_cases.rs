use orchestration_node::node_configuration::PeerRelayChoice;
use proptest::prelude::*;
use proptest::test_runner::{Config, TestCaseResult, TestRunner};
use serde_json::json;

use crate::rendezvous_pairing_properties::approver_desk::{
    ApproverDesk, JoinedPairing, TRANSCRIPT_CHANGED, WAITING_STATE,
    open_desk_or_panic, read_join_state, read_request,
};
use crate::rendezvous_pairing_properties::at_once::CommandOutcome;
use crate::rendezvous_pairing_properties::command_device::BareNode;
use crate::rendezvous_pairing_properties::meddling_server::JoiningRewrite;
use crate::support::test_device::fail;

pub fn check_on_desk<Cases, Check>(
    case_count: u32,
    cases: &Cases,
    check: Check,
) where
    Cases: Strategy,
    Check: Fn(&ApproverDesk, Cases::Value) -> TestCaseResult,
{
    let desk = open_desk_or_panic();
    let mut runner = TestRunner::new(Config::with_cases(case_count));

    let outcome = runner.run(cases, |value| {
        desk.reset_meddling();
        check(&desk, value)
    });

    desk.reset_meddling();
    assert!(outcome.is_ok(), "{outcome:?}");
}

pub fn check_joined_pairings<Cases, Check>(
    case_count: u32,
    cases: &Cases,
    check: Check,
) where
    Cases: Strategy,
    Check: Fn(&ApproverDesk, &JoinedPairing, Cases::Value) -> TestCaseResult,
{
    check_on_desk(case_count, cases, |desk, value| {
        let joined = desk.start_and_join().map_err(fail)?;
        check(desk, &joined, value)
    });
}

pub fn open_joined_bare_desk(
    peer_relay: PeerRelayChoice,
) -> Result<(ApproverDesk<BareNode>, JoinedPairing), TestCaseError> {
    let desk = ApproverDesk::open_bare(peer_relay).map_err(fail)?;
    let joined = desk.start_and_join().map_err(fail)?;
    Ok((desk, joined))
}

pub fn read_request_after_restart(
    reads_before_restart: usize,
) -> Result<(ApproverDesk, CommandOutcome), TestCaseError> {
    let mut desk = ApproverDesk::open().map_err(fail)?;
    let joined = desk.start_and_join().map_err(fail)?;
    for _ in 0..reads_before_restart {
        read_request(&desk.approver, &joined.code).map_err(fail)?;
    }

    desk.approver.restart().map_err(fail)?;
    let read_after_restart = read_request(&desk.approver, &joined.code);
    Ok((desk, read_after_restart))
}

pub fn check_changed_join_is_refused(
    desk: &ApproverDesk,
    joined: &JoinedPairing,
    rewrite: JoiningRewrite,
) -> TestCaseResult {
    let code = &joined.code;
    read_request(&desk.approver, code).map_err(fail)?;

    desk.server.rewrite_joining(Some(rewrite));
    let changed_read = read_request(&desk.approver, code);
    let changed_approval = desk.approve(&desk.approver, code);
    desk.reset_meddling();
    let join_state = read_join_state(&joined.joiner).map_err(fail)?;

    prop_assert_eq!(changed_read, Err(TRANSCRIPT_CHANGED.to_owned()));
    prop_assert_eq!(changed_approval, Err(TRANSCRIPT_CHANGED.to_owned()));
    prop_assert_eq!(join_state, json!(WAITING_STATE));
    Ok(())
}
