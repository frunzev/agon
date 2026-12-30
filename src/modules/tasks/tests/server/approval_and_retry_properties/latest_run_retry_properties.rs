use agon_modules::tasks::Run;
use axum::http::StatusCode;
use proptest::prelude::*;

use crate::server::single_active_run_properties::active_run_desk::{
    ActiveRunDesk, WorkKind, open_desk, work_kind_strategy,
};
use crate::support::server_properties::test_client::block_on;

const RETRY_CASES: u32 = 6;
const FEWEST_STOPPED_RUNS: usize = 2;
const MOST_STOPPED_RUNS: usize = 5;

fn older_run_refusal(kind: WorkKind) -> String {
    let kind_name = match kind {
        WorkKind::Task => "task",
        WorkKind::Job => "job",
    };
    format!("only the latest run of the {kind_name} can be retried")
}

async fn start_and_cancel_runs(
    desk: &ActiveRunDesk,
    run_count: usize,
) -> Vec<Run> {
    for _ in 0..run_count {
        let started: Run = desk.start().await.json();
        desk.cancel(&started).await;
    }
    desk.list_runs().await
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(RETRY_CASES))]

    #[test]
    fn test_retry_stored_run_property_an_older_run_is_refused(
        kind in work_kind_strategy(),
        run_count in FEWEST_STOPPED_RUNS..=MOST_STOPPED_RUNS,
        older_choice in any::<usize>(),
    ) {
        let desk = open_desk(kind.schedule());

        let (runs_before, task_before, response, runs_after, task_after) =
            block_on(async {
                let runs_before =
                    start_and_cancel_runs(&desk, run_count).await;
                let task_before = desk.read_task().await;
                let older_run = &runs_before[older_choice % (run_count - 1)];
                let response = desk.retry(older_run).await;
                let runs_after = desk.list_runs().await;
                let task_after = desk.read_task().await;
                (runs_before, task_before, response, runs_after, task_after)
            });

        prop_assert_eq!(response.status, StatusCode::CONFLICT);
        prop_assert_eq!(response.error_message(), older_run_refusal(kind));
        prop_assert_eq!(runs_after, runs_before);
        prop_assert_eq!(task_after, task_before);
    }
}
