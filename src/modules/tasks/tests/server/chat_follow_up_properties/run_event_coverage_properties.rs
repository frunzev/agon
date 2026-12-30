use agon_modules::devices::ABANDONED_STEP_TIMEOUT;
use agon_modules::tasks::{
    Run, RunEvent, StepStatus, requeue_abandoned_steps,
};
use axum::http::StatusCode;
use chrono::{DateTime, TimeDelta};
use proptest::prelude::*;

use crate::server::chat_follow_up_properties::follow_up_desk::{
    FollowUpDesk, find_latest_run, open_follow_up_desk, run_endings_strategy,
};
use crate::server::server_properties::run_status_summary::status_shown_for;
use crate::support::server_properties::follow_up_fixtures::{
    agent_message, chat_texts, run_ending_strategy,
};
use crate::support::server_properties::run_fixtures::post_events;
use crate::support::server_properties::test_client::block_on;

const COVERAGE_CASES: u32 = 6;
const SILENCE_PAST_TIMEOUT: TimeDelta = TimeDelta::minutes(1);

async fn abandon_a_running_latest_run(desk: &FollowUpDesk) -> Run {
    let started: Run = desk.start().await.json();
    let claimed = desk.claim().await.expect("the runner claims the run");
    desk.change_step(&claimed, StepStatus::Running).await;
    desk.test
        .clock
        .advance(ABANDONED_STEP_TIMEOUT + SILENCE_PAST_TIMEOUT);
    requeue_abandoned_steps(&desk.test.server, DateTime::UNIX_EPOCH)
        .expect("the scheduler pass saves its changes");
    desk.read_run(&started).await
}

async fn finish_and_message_in_one_batch(desk: &FollowUpDesk) -> Run {
    let response = desk.start().await;
    assert_eq!(response.status, StatusCode::CREATED, "{response:?}");
    let claimed = desk.claim().await.expect("the runner claims the run");
    desk.change_step(&claimed, StepStatus::Running).await;
    let events = vec![
        RunEvent::StepStatusChanged {
            step_name: claimed.steps[0].name.clone(),
            status: StepStatus::Done,
        },
        RunEvent::ChatAppended {
            message: agent_message(&desk.test, 0),
        },
    ];
    let (status, run) =
        post_events(&desk.test, &desk.runner, &claimed, events).await;
    assert_eq!(status, StatusCode::OK);
    run.expect("the batch is stored")
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(COVERAGE_CASES))]

    #[test]
    fn test_send_person_message_property_the_answer_is_the_stored_run(
        endings in run_endings_strategy(),
    ) {
        let (answered, stored) = block_on(async {
            let desk = open_follow_up_desk().await;
            let runs = desk.run_all_to_end(&endings).await;
            let latest_run = find_latest_run(&runs).expect("runs exist");
            let answered: Run = desk.send_message(latest_run, 0).await.json();
            (answered, desk.read_run(latest_run).await)
        });

        prop_assert_eq!(answered, stored);
    }

    #[test]
    fn test_find_latest_run_property_a_new_run_takes_over_the_row(
        endings in run_endings_strategy(),
    ) {
        let (task_status, newest) = block_on(async {
            let desk = open_follow_up_desk().await;
            desk.run_all_to_end(&endings).await;
            let newest: Run = desk.start().await.json();
            (desk.read_task().await.status, newest)
        });

        prop_assert_eq!(task_status, status_shown_for(newest.status));
    }

    #[test]
    fn test_record_run_events_property_a_finishing_batch_keeps_the_message(
        _round in 0_u8..1,
    ) {
        let (woken, task_status) = block_on(async {
            let desk = open_follow_up_desk().await;
            let woken = finish_and_message_in_one_batch(&desk).await;
            (woken, desk.read_task().await.status)
        });

        prop_assert_eq!(chat_texts(&woken).len(), 1);
        prop_assert_eq!(task_status, status_shown_for(woken.status));
    }

    #[test]
    fn test_release_abandoned_steps_property_the_row_follows_the_requeue(
        endings in proptest::collection::vec(run_ending_strategy(), 0..3),
    ) {
        let (released, task_status) = block_on(async {
            let desk = open_follow_up_desk().await;
            desk.run_all_to_end(&endings).await;
            let released = abandon_a_running_latest_run(&desk).await;
            (released, desk.read_task().await.status)
        });

        prop_assert_eq!(task_status, status_shown_for(released.status));
    }
}
