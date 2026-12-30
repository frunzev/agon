use agon_modules::devices::StoredState;
use agon_modules::tasks::{Run, RunStatus, StepStatus, is_run_finished};
use axum::http::StatusCode;
use proptest::prelude::*;

use crate::server::chat_follow_up_properties::follow_up_desk::{
    FollowUpDesk, find_latest_run, open_follow_up_desk, run_endings_strategy,
};
use crate::server::server_properties::run_status_summary::count_active_runs;
use crate::support::server_properties::follow_up_fixtures::RunEnding;
use crate::support::server_properties::saved_state::restart_after_change;
use crate::support::server_properties::test_client::block_on;

const LEGACY_CASES: u32 = 6;

fn reopen_as_left_by_an_old_retry(run: &Run) -> Run {
    let mut steps = run.steps.clone();
    steps[0].status = StepStatus::Running;
    steps[0].finished_at = None;
    Run {
        status: RunStatus::Running,
        steps,
        failure: None,
        finished_at: None,
        ..run.clone()
    }
}

fn keep_oldest_run_active(state: &mut StoredState) {
    let oldest_id = state
        .runs
        .values()
        .min_by_key(|record| record.run.number)
        .map(|record| record.run.id)
        .expect("a run exists");
    let record = state.runs.get_mut(&oldest_id).expect("the run is stored");
    record.run = reopen_as_left_by_an_old_retry(&record.run);
}

async fn open_desk_with_a_legacy_active_run(
    endings: &[RunEnding],
) -> FollowUpDesk {
    let desk = open_follow_up_desk().await;
    desk.run_all_to_end(endings).await;
    FollowUpDesk {
        test: restart_after_change(&desk.test, keep_oldest_run_active),
        ..desk
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(LEGACY_CASES))]

    #[test]
    fn test_has_other_active_run_property_a_message_never_adds_a_second(
        endings in run_endings_strategy(),
    ) {
        let (sent_status, runs_after) = block_on(async {
            let desk = open_desk_with_a_legacy_active_run(&endings).await;
            let desk_runs = desk.list_runs().await;
            let latest = find_latest_run(&desk_runs).expect("runs exist");
            let sent = desk.send_message(latest, 0).await;
            (sent.status, desk.list_runs().await)
        });

        prop_assert_eq!(sent_status, StatusCode::CONFLICT);
        prop_assert_eq!(count_active_runs(&runs_after), 1);
        prop_assert!(!is_run_finished(runs_after[0].status));
    }
}
