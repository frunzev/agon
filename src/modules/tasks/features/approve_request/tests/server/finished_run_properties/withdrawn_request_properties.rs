use agon_modules::devices::DeviceRole;
use agon_shared::changes::ChangeTopic;
use proptest::prelude::*;

use super::approval_ending_support::{
    SUMMARY_PATTERN, ask_during, ask_for_approval, ask_while_running, end_run,
    find_listed, list_approvals, list_open_requests, run_ending,
};
use super::owner_decisions::decide_as_owner;
use crate::run_task::server::server_properties::parallel_unfinished_work_tests::{
    HOLDER_SLOTS, hold_both_steps,
};
use crate::support::server_properties::fixtures::{
    heartbeat_with, send_heartbeat,
};
use crate::support::server_properties::run_fixtures::start_run_claimed_by;
use crate::support::server_properties::saved_state::{
    list_topics_after, read_state,
};
use crate::support::server_properties::test_client::{TestServer, block_on};

fn runner_role() -> impl Strategy<Value = DeviceRole> {
    prop_oneof![Just(DeviceRole::Runner), Just(DeviceRole::ClientAndRunner)]
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(4))]

    #[test]
    fn test_withdraw_forsaken_requests_property_no_device_shows_it_open(
        summary in SUMMARY_PATTERN,
        ending in run_ending(),
        role in runner_role(),
    ) {
        let test = TestServer::start();

        let shown_requests = block_on(async {
            let claimed = start_run_claimed_by(&test, role).await;
            let approval = ask_during(&test, &claimed, &summary).await;
            end_run(&test, &claimed, ending).await;
            let mut shown_requests = Vec::new();
            for device in [&claimed.account.owner, &claimed.holder] {
                let listed = list_approvals(&test, device).await;
                let shown = find_listed(&listed, &approval).cloned();
                shown_requests.push(shown.expect("it stays listed"));
            }
            shown_requests
        });

        for request in shown_requests {
            prop_assert!(!request.is_waiting(), "{:?}", request);
        }
    }

    #[test]
    fn test_withdraw_forsaken_requests_property_tells_the_devices(
        summary in SUMMARY_PATTERN,
        ending in run_ending(),
        is_decided in any::<bool>(),
    ) {
        let test = TestServer::start();

        let topics = block_on(async {
            let (claimed, approval) = ask_while_running(&test, &summary).await;
            if is_decided {
                decide_as_owner(&test, &claimed, &approval, true).await;
            }
            let earlier_sequence = read_state(&test).latest_sequence;
            end_run(&test, &claimed, ending).await;
            list_topics_after(&test, earlier_sequence)
        });

        let is_told = topics.contains(&ChangeTopic::Approvals);
        prop_assert_eq!(is_told, !is_decided, "{:?}", topics);
    }

    #[test]
    fn test_release_steps_property_only_the_lost_runner_asks_no_more(
        summary in SUMMARY_PATTERN,
    ) {
        let test = TestServer::start();

        let (kept_request, open_requests) = block_on(async {
            let (started, _held_steps) = hold_both_steps(&test).await;
            let lost_runner = &started.runners[0];
            let other_runner = &started.runners[1];
            let run = &started.run;
            ask_for_approval(&test, lost_runner, run, &summary).await;
            let kept_request =
                ask_for_approval(&test, other_runner, run, &summary).await;

            let idle = heartbeat_with(&[], HOLDER_SLOTS, 0);
            send_heartbeat(&test, lost_runner, &idle).await;
            let owner = &started.account.owner;
            (kept_request.id, list_open_requests(&test, owner).await)
        });

        prop_assert_eq!(open_requests, vec![kept_request]);
    }
}
