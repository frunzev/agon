use std::time::{Duration, Instant};

use proptest::prelude::*;
use serde_json::json;

use crate::node_leftover_properties::slow_board::{
    SilentBoardDevice, SilentBoardProxy,
};
use crate::rendezvous_pairing_properties::approver_desk::{
    ApproverDesk, start_pairing,
};
use crate::rendezvous_pairing_properties::board_failure_checks::{
    RENDEZVOUS_PROBLEM_START, check_approval_after_word_reads,
    read_reply_problem, start_pairing_and_read_problems,
};
use crate::support::test_device::fail;

const BOARD_CASES: u32 = 2;
const MOST_STARTS: usize = 2;
const LONGEST_CODE_WAIT: Duration = Duration::from_secs(12);

fn open_silent_desk(
    proxy: &SilentBoardProxy,
) -> Result<ApproverDesk<SilentBoardDevice>, String> {
    let device = SilentBoardDevice::start(proxy)?;
    ApproverDesk::open_with(device)
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(BOARD_CASES))]

    #[test]
    fn test_announce_code_property_a_silent_board_never_holds_the_code(
        start_count in 1..=MOST_STARTS,
    ) {
        let proxy = SilentBoardProxy::start().map_err(fail)?;
        let desk = open_silent_desk(&proxy).map_err(fail)?;

        for _ in 0..start_count {
            let started_at = Instant::now();
            let session = start_pairing(&desk.approver).map_err(fail)?;
            let waited = started_at.elapsed();

            let reply_problem = read_reply_problem(&session);
            prop_assert!(waited < LONGEST_CODE_WAIT, "{:?}", waited);
            prop_assert!(session["display_code"].is_string());
            prop_assert!(
                reply_problem.starts_with(RENDEZVOUS_PROBLEM_START),
                "{}",
                reply_problem
            );
        }
    }

    #[test]
    fn test_announce_code_property_a_silent_board_is_the_status_problem(
        start_count in 1..=MOST_STARTS,
    ) {
        let proxy = SilentBoardProxy::start().map_err(fail)?;
        let desk = open_silent_desk(&proxy).map_err(fail)?;
        let tunnels_before = proxy.count_board_tunnels().map_err(fail)?;

        for _ in 0..start_count {
            let problems =
                start_pairing_and_read_problems(&desk.approver).map_err(fail)?;

            prop_assert_eq!(
                problems.status_problem,
                json!(problems.reply_problem)
            );
        }
        let tunnels_after = proxy.count_board_tunnels().map_err(fail)?;

        prop_assert_eq!(tunnels_before, 0);
        prop_assert!(tunnels_after >= start_count, "{}", tunnels_after);
    }

    #[test]
    fn test_announce_code_property_a_silent_board_never_blocks_pairing(
        reads_before_approval in 1..=MOST_STARTS,
    ) {
        let proxy = SilentBoardProxy::start().map_err(fail)?;
        let desk = open_silent_desk(&proxy).map_err(fail)?;
        let joined = desk.start_and_join().map_err(fail)?;

        check_approval_after_word_reads(
            &desk,
            &joined,
            reads_before_approval,
        )?;
    }
}
