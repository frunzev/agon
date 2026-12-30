use agon_modules::tasks::Run;
use axum::http::StatusCode;
use proptest::prelude::*;

use crate::server::approval_and_retry_properties::two_task_desk::{
    TwoTaskDesk, open_two_task_desk,
};
use crate::support::server_properties::test_client::block_on;

const NUMBER_CASES: u32 = 6;
const MOST_RUNS_PER_TASK: usize = 4;

fn run_numbers(runs: &[Run]) -> Vec<u32> {
    runs.iter().map(|run| run.number).collect()
}

fn numbers_from_one(count: usize) -> Vec<u32> {
    (1..=count)
        .map(|number| u32::try_from(number).unwrap_or(u32::MAX))
        .collect()
}

async fn open_desk_with_stopped_runs(
    run_count: usize,
) -> (TwoTaskDesk, Vec<Run>) {
    let desk = open_two_task_desk().await;
    for _ in 0..run_count {
        desk.start_and_cancel(desk.first_task).await;
    }
    let runs = desk.list_runs(desk.first_task).await;
    (desk, runs)
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(NUMBER_CASES))]

    #[test]
    fn test_next_run_number_property_a_retry_takes_no_new_number(
        run_count in 1..=MOST_RUNS_PER_TASK,
    ) {
        let numbers = block_on(async {
            let (desk, runs) = open_desk_with_stopped_runs(run_count).await;
            let retried: Run = desk.retry(&runs[run_count - 1]).await.json();
            desk.cancel(&retried).await;
            desk.start_and_cancel(desk.first_task).await;
            run_numbers(&desk.list_runs(desk.first_task).await)
        });

        prop_assert_eq!(numbers, numbers_from_one(run_count + 1));
    }

    #[test]
    fn test_find_latest_run_number_property_other_tasks_runs_never_count(
        later_runs in 1..=MOST_RUNS_PER_TASK,
    ) {
        let status = block_on(async {
            let desk = open_two_task_desk().await;
            let only_run = desk.start_and_cancel(desk.first_task).await;
            for _ in 0..later_runs {
                desk.start_and_cancel(desk.second_task).await;
            }
            desk.retry(&only_run).await.status
        });

        prop_assert_eq!(status, StatusCode::OK);
    }

    #[test]
    fn test_refuse_retrying_older_run_property_the_older_run_stays_stopped(
        run_count in 2..=MOST_RUNS_PER_TASK,
        older_choice in any::<usize>(),
    ) {
        let (before, after) = block_on(async {
            let (desk, before) = open_desk_with_stopped_runs(run_count).await;
            let older_run = &before[older_choice % (run_count - 1)];
            desk.retry(older_run).await;
            let after = desk.list_runs(desk.first_task).await;
            (before, after)
        });

        prop_assert_eq!(after, before);
    }
}
