use axum::http::StatusCode;
use proptest::prelude::*;

use crate::chat_follow_up_properties::follow_up_desk::{
    count_active_runs, open_follow_up_desk, run_endings_strategy,
};
use crate::follow_up_fixtures::count_waiting_steps;
use crate::test_client::block_on;

const RELAY_CASES: u32 = 6;

proptest! {
    #![proptest_config(ProptestConfig::with_cases(RELAY_CASES))]

    #[test]
    fn test_apply_run_event_property_a_relay_leaves_an_older_run_finished(
        endings in run_endings_strategy(),
        older_choice in any::<usize>(),
    ) {
        let (older_before, relayed, older_after, runs_after) =
            block_on(async {
                let desk = open_follow_up_desk().await;
                let older_before =
                    desk.run_all_and_pick_older(&endings, older_choice).await;
                let relayed = desk.relay_message(&older_before, 0).await;
                let older_after = desk.read_run(&older_before).await;
                (older_before, relayed, older_after, desk.list_runs().await)
            });

        prop_assert_eq!(relayed.0, StatusCode::OK);
        prop_assert_eq!(older_after.status, older_before.status);
        prop_assert_eq!(older_after.finished_at, older_before.finished_at);
        prop_assert_eq!(count_waiting_steps(&older_after), 0);
        prop_assert_eq!(count_active_runs(&runs_after), 0);
    }
}
