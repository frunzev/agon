use axum::http::StatusCode;
use proptest::prelude::*;

use crate::finished_run_properties::approval_ending_support::{
    SUMMARY_PATTERN, ask_while_running, choose_decision, decide_approval,
    find_listed, list_approvals, run_ending,
};
use crate::finished_run_properties::ended_questions::ask_then_end_run;
use crate::test_client::{TestServer, block_on};

proptest! {
    #![proptest_config(ProptestConfig::with_cases(4))]

    #[test]
    fn test_visible_approvals_property_shows_questions_of_running_runs(
        summary in SUMMARY_PATTERN,
    ) {
        let test = TestServer::start();

        let (approval, shown_to_person) = block_on(async {
            let (claimed, approval) = ask_while_running(&test, &summary).await;
            let owner = &claimed.account.owner;
            let to_person = list_approvals(&test, owner).await;
            let shown_to_person = find_listed(&to_person, &approval).cloned();
            (approval, shown_to_person)
        });

        prop_assert_eq!(shown_to_person, Some(approval));
    }

    #[test]
    fn test_record_decision_property_a_refusal_holds_on_every_attempt(
        summary in SUMMARY_PATTERN,
        ending in run_ending(),
        attempts in prop::collection::vec(any::<bool>(), 1..4),
    ) {
        let test = TestServer::start();

        let statuses = block_on(async {
            let (claimed, approval) =
                ask_then_end_run(&test, &summary, ending).await;
            let owner = &claimed.account.owner;
            let mut statuses = Vec::new();
            for is_approved in attempts {
                let decision = choose_decision(is_approved);
                let status =
                    decide_approval(&test, owner, &approval, decision).await;
                statuses.push(status);
            }
            statuses
        });

        for status in statuses {
            prop_assert_eq!(status, StatusCode::CONFLICT);
        }
    }
}
