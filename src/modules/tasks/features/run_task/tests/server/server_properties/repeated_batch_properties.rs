use agon_modules::tasks::{RunEvent, RunEventsRequest, RunStatus};
use agon_shared::ids::generate_uuid;
use axum::http::StatusCode;
use proptest::prelude::*;

use crate::support::server_properties::device_role_fixtures::read_state;
use crate::support::server_properties::run_fixtures::{
    numbered_log_events, post_batch, start_claimed_run,
};
use crate::support::server_properties::test_client::{TestServer, block_on};

const MOST_LINES: usize = 5;
const MOST_REPEATS: usize = 4;
const REMEMBERED_BATCHES: usize = 64;
const MOST_FORGOTTEN: usize = 3;

fn name_batch(events: Vec<RunEvent>) -> RunEventsRequest {
    RunEventsRequest {
        batch_id: Some(generate_uuid()),
        events,
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(4))]

    #[test]
    fn test_is_batch_received_property_a_repeated_batch_counts_once(
        line_count in 1..MOST_LINES,
        repeat_count in 2..MOST_REPEATS,
    ) {
        let test = TestServer::start();
        let (answers, stored, events) = block_on(async {
            let claimed = start_claimed_run(&test).await;
            let step_name = &claimed.run.steps[0].name;
            let events =
                numbered_log_events(test.now(), step_name, line_count);
            let mut batches = Vec::new();
            for event in &events {
                batches.push(name_batch(vec![event.clone()]));
            }
            batches.push(name_batch(vec![RunEvent::Finished]));
            let mut answers = Vec::new();
            for batch in &batches {
                for _ in 0..repeat_count {
                    let holder = &claimed.holder;
                    let (status, _run) =
                        post_batch(&test, holder, &claimed.run, batch).await;
                    answers.push(status);
                }
            }
            let stored = read_state(&test).runs[&claimed.run.id].run.clone();
            (answers, stored, events)
        });

        prop_assert!(answers.iter().all(|status| *status == StatusCode::OK));
        prop_assert_eq!(stored.status, RunStatus::Done);
        let mut stored_events = Vec::new();
        for line in stored.log {
            stored_events.push(RunEvent::LogAppended { line });
        }
        prop_assert_eq!(stored_events, events);
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(1))]

    #[test]
    fn test_remember_batch_property_keeps_only_the_latest_ones(
        forgotten_count in 1..MOST_FORGOTTEN,
    ) {
        let test = TestServer::start();
        let mut batch_ids = Vec::new();

        let received_batches = block_on(async {
            let claimed = start_claimed_run(&test).await;
            for _ in 0..REMEMBERED_BATCHES + forgotten_count {
                let batch = name_batch(Vec::new());
                batch_ids.extend(batch.batch_id);
                let holder = &claimed.holder;
                post_batch(&test, holder, &claimed.run, &batch).await;
            }
            read_state(&test).runs[&claimed.run.id]
                .received_batches
                .clone()
        });

        prop_assert_eq!(received_batches, &batch_ids[forgotten_count..]);
    }
}
