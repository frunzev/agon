use agon_modules::tasks::is_run_finished;
use axum::http::StatusCode;
use proptest::prelude::*;

use crate::server::chat_follow_up_properties::follow_up_desk::{
    FEWEST_RUNS, MOST_RUNS, open_follow_up_desk,
};
use crate::support::server_properties::follow_up_fixtures::RunEnding;
use crate::support::server_properties::test_client::block_on;

const LATEST_CASES: u32 = 6;
const OLDER_RETRY_REFUSAL: &str =
    "only the latest run of the task can be retried";

fn retryable_endings_strategy() -> impl Strategy<Value = Vec<RunEnding>> {
    let ending =
        prop_oneof![Just(RunEnding::Failed), Just(RunEnding::Cancelled)];
    proptest::collection::vec(ending, FEWEST_RUNS..=MOST_RUNS)
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(LATEST_CASES))]

    #[test]
    fn test_is_latest_run_property_wakes_and_retries_agree(
        endings in retryable_endings_strategy(),
        chosen in any::<usize>(),
    ) {
        let (retry_refusal, is_active_after) = block_on(async {
            let desk = open_follow_up_desk().await;
            let runs = desk.run_all_to_end(&endings).await;
            let chosen_run = runs[chosen % runs.len()].clone();
            let retried = desk.retry(&chosen_run).await;
            let is_refused_as_older = retried.status == StatusCode::CONFLICT
                && retried.error_message() == OLDER_RETRY_REFUSAL;
            let is_reopened_by_retry = retried.status == StatusCode::OK;
            if !is_reopened_by_retry {
                desk.send_message(&chosen_run, 0).await;
            }
            let after = desk.read_run(&chosen_run).await;
            (is_refused_as_older, !is_run_finished(after.status))
        });

        prop_assert_eq!(retry_refusal, !is_active_after);
    }
}
