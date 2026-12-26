use std::time::{Duration, Instant};

use proptest::prelude::*;

use crate::node_leftover_properties::slow_board::{
    SilentBoardDevice, SilentBoardProxy,
};
use crate::rendezvous_pairing_properties::approver_desk::{
    ApproverDesk, start_pairing,
};
use crate::rendezvous_pairing_properties::board_failure_checks::{
    RENDEZVOUS_PROBLEM_START, read_reply_problem,
};
use crate::support::test_device::fail;

const BOARD_CASES: u32 = 1;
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
}
