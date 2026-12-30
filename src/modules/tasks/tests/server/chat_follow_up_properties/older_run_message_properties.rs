use agon_modules::tasks::{Run, RunEvent, is_run_finished};
use axum::http::StatusCode;
use proptest::prelude::*;

use crate::server::chat_follow_up_properties::follow_up_desk::{
    open_follow_up_desk, run_endings_strategy,
};
use crate::server::server_properties::run_status_summary::count_active_runs;
use crate::support::server_properties::follow_up_fixtures::{
    RunEnding, agent_message, count_waiting_steps, run_ending_strategy,
};
use crate::support::server_properties::run_fixtures::post_events;
use crate::support::server_properties::test_client::block_on;

const MESSAGE_CASES: u32 = 6;
const MOST_MESSAGES: usize = 3;
const NEWER_RUN_REFUSAL: &str =
    "a newer run took over, so write your message there";

proptest! {
    #![proptest_config(ProptestConfig::with_cases(MESSAGE_CASES))]

    #[test]
    fn test_wake_run_property_an_older_run_says_where_to_write(
        endings in run_endings_strategy(),
        has_active_run in any::<bool>(),
        message_count in 1..=MOST_MESSAGES,
    ) {
        let (runs_before, refusals, runs_after) = block_on(async {
            let desk = open_follow_up_desk().await;
            desk.run_all_to_end(&endings).await;
            if has_active_run {
                desk.start().await;
            }
            let runs_before = desk.list_runs().await;
            let mut refusals = Vec::new();
            for position in 0..message_count {
                let refused = desk.send_message(&runs_before[0], position);
                refusals.push(refused.await);
            }
            (runs_before, refusals, desk.list_runs().await)
        });

        for refusal in refusals {
            prop_assert_eq!(refusal.status, StatusCode::CONFLICT);
            prop_assert_eq!(refusal.error_message(), NEWER_RUN_REFUSAL);
        }
        prop_assert_eq!(runs_after, runs_before);
    }

    #[test]
    fn test_go_on_with_unread_messages_property_an_older_run_stays_ended(
        message_count in 1..=MOST_MESSAGES,
    ) {
        let (status, runs_after) = block_on(async {
            let desk = open_follow_up_desk().await;
            desk.start().await;
            let older = desk.claim().await.expect("the run is claimed");
            for position in 0..message_count {
                desk.send_message(&older, position).await;
            }
            desk.end(&older, RunEnding::Cancelled).await;
            desk.run_to_end(RunEnding::Done).await;
            let message = agent_message(&desk.test, message_count);
            let events = vec![RunEvent::ChatAppended { message }];
            let (status, _run) =
                post_events(&desk.test, &desk.runner, &older, events).await;
            (status, desk.list_runs().await)
        });

        prop_assert_eq!(status, StatusCode::OK);
        prop_assert_eq!(count_active_runs(&runs_after), 0);
    }

    #[test]
    fn test_wake_run_property_a_single_run_is_its_own_latest(
        ending in run_ending_strategy(),
    ) {
        let woken = block_on(async {
            let desk = open_follow_up_desk().await;
            let only_run = desk.run_to_end(ending).await;
            let response = desk.send_message(&only_run, 0).await;
            let woken: Run = response.json();
            woken
        });

        prop_assert!(!is_run_finished(woken.status), "{:?}", woken);
        prop_assert_eq!(count_waiting_steps(&woken), 1);
    }
}
