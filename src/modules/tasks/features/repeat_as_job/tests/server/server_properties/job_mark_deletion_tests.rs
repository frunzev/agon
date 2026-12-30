use std::collections::BTreeSet;

use agon_modules::tasks::{RunnerTarget, TaskStart};
use chrono::Utc;
use proptest::collection::vec;
use proptest::prelude::*;

use crate::support::server_properties::deletion_fixtures::{
    assert_deleted, nightly_schedule, task_path,
};
use crate::support::server_properties::fixtures::{
    create_account, create_project, one_agent_task, save_task,
};
use crate::support::server_properties::saved_state::{
    read_state, restart_after_change,
};
use crate::support::server_properties::test_client::{TestServer, block_on};

const DELETION_CASES: u32 = 6;
const MOST_JOBS: usize = 4;

proptest! {
    #![proptest_config(ProptestConfig::with_cases(DELETION_CASES))]

    #[test]
    fn test_remove_tasks_with_runs_property_forgets_only_deleted_job_marks(
        deletion_choices in vec(any::<bool>(), 1..=MOST_JOBS),
    ) {
        let test = TestServer::start();
        let (account, jobs) = block_on(async {
            let account = create_account(&test).await;
            let project = create_project(&test, &account).await;
            let mut jobs = Vec::new();
            for _ in &deletion_choices {
                let job = one_agent_task(
                    project.id,
                    RunnerTarget::AnyFreeRunner,
                    Some(nightly_schedule()),
                );
                save_task(&test, &account, job.clone(), TaskStart::Later)
                    .await;
                jobs.push(job);
            }
            (account, jobs)
        });
        let restarted = restart_after_change(&test, |state| {
            for job in &jobs {
                state.job_marks.insert(job.id, Utc::now());
            }
        });

        let mut kept_ids = BTreeSet::new();
        for (job, is_deleted) in jobs.iter().zip(&deletion_choices) {
            if *is_deleted {
                let path = task_path(job.id);
                let deleting = restarted.delete(&account.owner, &path);
                assert_deleted(&block_on(deleting));
            } else {
                kept_ids.insert(job.id);
            }
        }

        let marks = read_state(&restarted).job_marks;
        let marked_ids: BTreeSet<_> = marks.into_keys().collect();
        prop_assert_eq!(marked_ids, kept_ids);
    }
}
