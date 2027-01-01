use agon_modules::tasks::{
    RunnerTarget, Task, TaskStart, UpdateTaskRequest, find_due_jobs,
    next_run_after,
};
use axum::http::StatusCode;
use chrono::TimeDelta;
use proptest::prelude::*;

use crate::support::server_properties::deletion_fixtures::task_path;
use crate::support::server_properties::fixtures::{
    create_account, create_project, one_agent_task, save_task,
};
use crate::support::server_properties::saved_state::read_state;
use crate::support::server_properties::schedule_samples::schedule_strategy;
use crate::support::server_properties::test_client::{TestServer, block_on};

const CHANGE_CASES: u32 = 6;
const MOST_MINUTES: i64 = 3_000;

proptest! {
    #![proptest_config(ProptestConfig::with_cases(CHANGE_CASES))]

    #[test]
    fn test_replace_task_property_a_new_schedule_counts_from_its_change(
        first_schedule in schedule_strategy(),
        new_schedule in schedule_strategy(),
        minutes_before_change in 0..MOST_MINUTES,
        minutes_after_change in 0..MOST_MINUTES,
    ) {
        prop_assume!(first_schedule != new_schedule);
        let test = TestServer::start();
        let (update_status, job) = block_on(async {
            let account = create_account(&test).await;
            let project = create_project(&test, &account).await;
            let job = one_agent_task(
                project.id,
                RunnerTarget::AnyFreeRunner,
                Some(first_schedule),
            );
            save_task(&test, &account, job.clone(), TaskStart::Later).await;
            test.clock.advance(TimeDelta::minutes(minutes_before_change));
            let task = Task {
                schedule: Some(new_schedule.clone()),
                ..job
            };
            let path = task_path(task.id);
            let request = UpdateTaskRequest { task: task.clone() };
            let updated = test.put(&account.owner, &path, &request).await;
            (updated.status, task)
        });
        let changed_at = test.now();
        let checked_at =
            changed_at + TimeDelta::minutes(minutes_after_change);

        let state = read_state(&test);
        let is_due = find_due_jobs(&state, checked_at).contains(&job.id);

        let next_run = next_run_after(&new_schedule, changed_at)?;
        prop_assert_eq!(update_status, StatusCode::OK);
        prop_assert!(find_due_jobs(&state, changed_at).is_empty());
        prop_assert_eq!(is_due, next_run <= checked_at);
    }
}
