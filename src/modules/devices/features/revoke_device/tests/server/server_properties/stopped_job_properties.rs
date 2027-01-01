use agon_modules::tasks::{
    RunnerTarget, TaskStart, UpdateTaskRequest, find_due_jobs, next_run_after,
};
use axum::http::StatusCode;
use chrono::TimeDelta;
use proptest::prelude::*;

use crate::support::server_properties::deletion_fixtures::task_path;
use crate::support::server_properties::fixtures::{
    create_account, create_project, one_agent_task, save_task,
};
use crate::support::server_properties::helper_device::{
    HELPER_SEED, pair_helper,
};
use crate::support::server_properties::removal_fixtures::revoke;
use crate::support::server_properties::saved_state::read_state;
use crate::support::server_properties::schedule_samples::schedule_strategy;
use crate::support::server_properties::test_client::{TestServer, block_on};

const JOB_CASES: u32 = 8;
const MOST_MINUTES: i64 = 3_000;

proptest! {
    #![proptest_config(ProptestConfig::with_cases(JOB_CASES))]

    #[test]
    fn test_find_due_jobs_property_only_trusted_devices_repeat_work(
        schedule in schedule_strategy(),
        is_changed_by_owner in any::<bool>(),
        minutes_later in 0..MOST_MINUTES,
    ) {
        let test = TestServer::start();
        let job = block_on(async {
            let account = create_account(&test).await;
            let helper = pair_helper(&test, &account).await;
            let project = create_project(&test, &account).await;
            let job = one_agent_task(
                project.id,
                RunnerTarget::AnyFreeRunner,
                Some(schedule.clone()),
            );
            save_task(&test, &helper, job.clone(), TaskStart::Later).await;
            if is_changed_by_owner {
                let request = UpdateTaskRequest { task: job.clone() };
                let path = task_path(job.id);
                let changed =
                    test.put(&account.owner, &path, &request).await;
                assert_eq!(changed.status, StatusCode::OK);
            }
            revoke(&test, &account, HELPER_SEED).await;
            job
        });
        let checked_at = test.now() + TimeDelta::minutes(minutes_later);

        let is_due =
            find_due_jobs(&read_state(&test), checked_at).contains(&job.id);

        let has_come =
            next_run_after(&schedule, job.created_at)? <= checked_at;
        prop_assert_eq!(is_due, is_changed_by_owner && has_come);
    }

    #[test]
    fn test_replace_task_property_a_stopped_job_goes_on_from_its_saving(
        schedule in schedule_strategy(),
        minutes_stopped in 0..MOST_MINUTES,
        minutes_later in 0..MOST_MINUTES,
    ) {
        let test = TestServer::start();
        let job = block_on(async {
            let account = create_account(&test).await;
            let helper = pair_helper(&test, &account).await;
            let project = create_project(&test, &account).await;
            let job = one_agent_task(
                project.id,
                RunnerTarget::AnyFreeRunner,
                Some(schedule.clone()),
            );
            save_task(&test, &helper, job.clone(), TaskStart::Later).await;
            revoke(&test, &account, HELPER_SEED).await;
            test.clock.advance(TimeDelta::minutes(minutes_stopped));
            let request = UpdateTaskRequest { task: job.clone() };
            let path = task_path(job.id);
            let saved = test.put(&account.owner, &path, &request).await;
            assert_eq!(saved.status, StatusCode::OK);
            job
        });
        let saved_at = test.now();
        let checked_at = saved_at + TimeDelta::minutes(minutes_later);

        let is_due =
            find_due_jobs(&read_state(&test), checked_at).contains(&job.id);

        let next_run = next_run_after(&schedule, saved_at)?;
        prop_assert_eq!(is_due, next_run <= checked_at);
    }
}
