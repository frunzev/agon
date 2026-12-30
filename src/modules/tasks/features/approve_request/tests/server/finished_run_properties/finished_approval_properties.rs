use axum::http::StatusCode;
use proptest::prelude::*;

use super::approval_ending_support::{
    SUMMARY_PATTERN, ask_while_running, choose_decision, find_listed,
    list_approvals, run_ending,
};
use super::ended_questions::ask_then_end_run;
use crate::support::server_properties::approval_decisions::send_decision;
use crate::support::server_properties::test_client::{TestServer, block_on};

const LATE_REFUSAL: &str = "the agent no longer waits for this decision";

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

        let refusals = block_on(async {
            let (claimed, approval) =
                ask_then_end_run(&test, &summary, ending).await;
            let owner = &claimed.account.owner;
            let mut refusals = Vec::new();
            for is_approved in attempts {
                let decision = choose_decision(is_approved);
                let refusal =
                    send_decision(&test, owner, &approval, decision).await;
                refusals.push(refusal);
            }
            refusals
        });

        for refusal in refusals {
            prop_assert_eq!(refusal.status, StatusCode::CONFLICT);
            prop_assert_eq!(refusal.error_message(), LATE_REFUSAL);
        }
    }
}
