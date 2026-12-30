use agon_modules::agents::SkillImprovement;
use axum::http::StatusCode;
use proptest::prelude::*;

use super::approval_ending_support::{
    SUMMARY_PATTERN, ask_during, ask_for_approval, choose_decision, end_run,
    list_open_requests, run_ending,
};
use super::ended_questions::ask_then_end_run;
use crate::support::server_properties::follow_up_fixtures::send_person_message;
use crate::support::server_properties::run_fixtures::{
    ClaimedRun, claim_by_either, start_claimed_run,
};
use crate::support::server_properties::run_requests::retry_run;
use crate::support::server_properties::saved_state::restart_after_change;
use crate::support::server_properties::skill_improvement_fixtures::{
    decide, list_approvals, propose, start_with_skill,
};
use crate::support::server_properties::test_client::{TestServer, block_on};

#[derive(Clone, Copy, Debug)]
enum NextStart {
    Retry,
    Message,
}

fn next_start_strategy() -> impl Strategy<Value = NextStart> {
    prop_oneof![Just(NextStart::Retry), Just(NextStart::Message)]
}

async fn start_again(
    test: &TestServer,
    ended: &ClaimedRun,
    next_start: NextStart,
) {
    match next_start {
        NextStart::Retry => {
            let retried = retry_run(test, &ended.account, &ended.run).await;
            assert_eq!(retried.status, StatusCode::OK, "{retried:?}");
        }
        NextStart::Message => {
            let owner = &ended.account.owner;
            send_person_message(test, owner, &ended.run, 0).await;
        }
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(4))]

    #[test]
    fn test_withdraw_forsaken_requests_property_the_next_agent_asks_alone(
        summary in SUMMARY_PATTERN,
        ending in run_ending(),
        next_start in next_start_strategy(),
    ) {
        let test = TestServer::start();

        let (open_between, next_request, open_requests) = block_on(async {
            let (ended, _earlier_request) =
                ask_then_end_run(&test, &summary, ending).await;
            start_again(&test, &ended, next_start).await;
            let owner = &ended.account.owner;
            let open_between = list_open_requests(&test, owner).await;

            let ClaimedRun { account, holder, other, .. } = ended;
            let next = claim_by_either(&test, account, holder, other).await;
            let next_request = ask_during(&test, &next, &summary).await;
            let owner = &next.account.owner;
            let open_requests = list_open_requests(&test, owner).await;
            (open_between, next_request.id, open_requests)
        });

        prop_assert!(open_between.is_empty(), "{:?}", open_between);
        prop_assert_eq!(open_requests, vec![next_request]);
    }

    #[test]
    fn test_is_forsaken_property_a_request_after_the_end_never_opens(
        summary in SUMMARY_PATTERN,
        ending in run_ending(),
    ) {
        let test = TestServer::start();

        let (late_request, open_requests) = block_on(async {
            let claimed = start_claimed_run(&test).await;
            end_run(&test, &claimed, ending).await;
            let ClaimedRun { account, holder, run, .. } = &claimed;
            let late_request =
                ask_for_approval(&test, holder, run, &summary).await;
            let owner = &account.owner;
            (late_request, list_open_requests(&test, owner).await)
        });

        prop_assert!(!late_request.is_waiting(), "{:?}", late_request);
        prop_assert!(open_requests.is_empty(), "{:?}", open_requests);
    }

    #[test]
    fn test_is_forsaken_property_a_skill_proposal_outlives_its_run(
        ending in run_ending(),
        is_approved in any::<bool>(),
    ) {
        let test = TestServer::start();

        let (proposals, status) = block_on(async {
            let improvable =
                start_with_skill(&test, SkillImprovement::AskMe).await;
            let claimed = &improvable.claimed;
            let proposed = propose(&test, &claimed.holder, &improvable).await;
            assert_eq!(proposed, StatusCode::NO_CONTENT);
            end_run(&test, claimed, ending).await;

            let proposals = list_approvals(&test, &improvable).await;
            let proposal = &proposals[0];
            let decision = choose_decision(is_approved);
            let status = decide(&test, &improvable, proposal, decision).await;
            (proposals, status)
        });

        prop_assert!(proposals[0].is_waiting(), "{:?}", proposals);
        prop_assert_eq!(status, StatusCode::OK);
    }

    #[test]
    fn test_withdraw_earlier_requests_property_a_start_closes_them(
        summary in SUMMARY_PATTERN,
        ending in run_ending(),
    ) {
        let test = TestServer::start();

        let open_requests = block_on(async {
            let (ended, _request) =
                ask_then_end_run(&test, &summary, ending).await;
            let restarted = restart_after_change(&test, |state| {
                for approval in state.approvals.values_mut() {
                    approval.is_withdrawn = false;
                }
            });
            list_open_requests(&restarted, &ended.account.owner).await
        });

        prop_assert!(open_requests.is_empty(), "{:?}", open_requests);
    }
}
