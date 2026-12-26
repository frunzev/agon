use std::time::Duration;

use proptest::prelude::*;
use serde_json::Value;

use crate::rendezvous_pairing_properties::approver_desk::{
    ApproverDesk, PairingEnding, read_status_problem, start_pairing,
};
use crate::rendezvous_pairing_properties::board_failure_checks::RENDEZVOUS_PROBLEM_START;
use crate::rendezvous_pairing_properties::board_proxy::{
    BoardProxy, ProxiedNode, TunnelAnswer,
};
use crate::support::public_board_turn::wait_for_public_board_turn;
use crate::support::test_device::fail;
use crate::support::waiting::wait_for;

const WITHDRAWAL_CASES: u32 = 1;
const PUBLISHING_LIMIT: Duration = Duration::from_secs(60);

fn withdrawing_endings() -> impl Strategy<Value = PairingEnding> {
    prop_oneof![Just(PairingEnding::Cancel), Just(PairingEnding::Reject)]
}

fn start_published_pairing(
    desk: &ApproverDesk<ProxiedNode>,
) -> Result<Value, String> {
    wait_for(PUBLISHING_LIMIT, "a published code", || {
        let session = start_pairing(&desk.approver)?;
        let is_published = session["rendezvous_problem"].is_null();
        Ok(is_published.then_some(session))
    })
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(WITHDRAWAL_CASES))]

    #[test]
    fn test_withdraw_when_published_property_a_failed_withdrawal_is_named(
        ending in withdrawing_endings(),
    ) {
        let _board_turn = wait_for_public_board_turn();
        let proxy = BoardProxy::start(TunnelAnswer::Passage).map_err(fail)?;
        let device = ProxiedNode::start(&proxy).map_err(fail)?;
        let desk = ApproverDesk::open_with(device).map_err(fail)?;
        let session = start_published_pairing(&desk).map_err(fail)?;

        proxy.cut_tunnels();
        let ended = desk.end(&desk.approver, ending, &session["code"]);
        let status_problem =
            read_status_problem(&desk.approver).map_err(fail)?;

        prop_assert_eq!(ended, Ok(Value::Null));
        let problem_text = status_problem.as_str().unwrap_or_default();
        prop_assert!(
            problem_text.starts_with(RENDEZVOUS_PROBLEM_START),
            "{}",
            status_problem
        );
    }
}
