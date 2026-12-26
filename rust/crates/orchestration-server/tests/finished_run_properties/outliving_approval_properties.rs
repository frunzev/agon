use axum::http::StatusCode;
use proptest::prelude::*;

use crate::finished_run_properties::approval_ending_support::{
    SUMMARY_PATTERN, ask_while_running, choose_decision, end_run, find_listed,
    list_approvals, run_ending,
};
use crate::finished_run_properties::owner_decisions::{
    decide_as_owner, read_signed_decision,
};
use crate::test_client::{TestServer, block_on};

proptest! {
    #![proptest_config(ProptestConfig::with_cases(4))]

    #[test]
    fn test_asks_about_finished_run_property_a_decided_question_stays(
        summary in SUMMARY_PATTERN,
        ending in run_ending(),
        is_approved in any::<bool>(),
    ) {
        let test = TestServer::start();

        let (status, shown_decision) = block_on(async {
            let (claimed, approval) = ask_while_running(&test, &summary).await;
            let status =
                decide_as_owner(&test, &claimed, &approval, is_approved).await;
            end_run(&test, &claimed, ending).await;
            let owner = &claimed.account.owner;
            let to_person = list_approvals(&test, owner).await;
            let shown = find_listed(&to_person, &approval);
            let shown_decision = read_signed_decision(shown);
            (status, shown_decision)
        });

        prop_assert_eq!(status, StatusCode::OK);
        prop_assert_eq!(shown_decision, Some(choose_decision(is_approved)));
    }
}
