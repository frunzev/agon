use std::sync::Barrier;
use std::thread;

use chrono::TimeDelta;
use orchestration_api::updates::AuditView;
use orchestration_core::device::RunnerTarget;
use orchestration_server::{
    ABANDONED_STEP_TIMEOUT, ServerError, requeue_abandoned_steps,
};
use proptest::prelude::*;

use crate::claim_fixtures::{claim, create_account_with_runner, queue_runs};
use crate::fixtures::{Account, create_project};
use crate::test_client::{TestServer, block_on};

const REQUEUE_CASES: u32 = 8;
const RUNNER_SLOTS: u32 = 8;
const SCHEDULER_COUNTS: std::ops::RangeInclusive<usize> = 3..=5;
const RUN_COUNTS: std::ops::RangeInclusive<usize> = 4..=8;
const REQUEUE_EVENT_END: &str = "back to the queue";

async fn abandon_runs(test: &TestServer, run_count: usize) -> Account {
    let (account, runner) =
        create_account_with_runner(test, RUNNER_SLOTS).await;
    let project = create_project(test, &account).await;
    let target = RunnerTarget::AnyFreeRunner;
    queue_runs(test, &account, project.id, &target, run_count).await;
    for _position in 0..run_count {
        let claimed = claim(test, &runner).await;
        assert!(claimed.assignment.is_some());
    }
    test.clock
        .advance(ABANDONED_STEP_TIMEOUT + TimeDelta::seconds(1));
    account
}

fn requeue_at_once(
    test: &TestServer,
    scheduler_count: usize,
) -> Result<usize, ServerError> {
    let start_line = Barrier::new(scheduler_count);
    thread::scope(|scope| {
        let mut schedulers = Vec::new();
        for _position in 0..scheduler_count {
            schedulers.push(scope.spawn(|| {
                start_line.wait();
                requeue_abandoned_steps(&test.server)
            }));
        }
        let mut released_count = 0;
        for scheduler in schedulers {
            released_count += scheduler.join().expect("no panic")?;
        }
        Ok(released_count)
    })
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(REQUEUE_CASES))]

    #[test]
    fn test_requeue_abandoned_steps_property_each_step_is_released_once(
        run_count in RUN_COUNTS,
        scheduler_count in SCHEDULER_COUNTS,
    ) {
        let test = TestServer::start();
        let account = block_on(abandon_runs(&test, run_count));

        let released_count = requeue_at_once(&test, scheduler_count)?;

        let audit: AuditView =
            block_on(test.get(&account.owner, "/audit")).json();
        let requeue_events = audit
            .entries
            .iter()
            .filter(|entry| entry.event.ends_with(REQUEUE_EVENT_END))
            .count();
        prop_assert_eq!(released_count, run_count);
        prop_assert_eq!(requeue_events, run_count);
        prop_assert!(audit.intact);
        for record in test.server.snapshot_state()?.runs.values() {
            prop_assert_eq!(&record.run.steps[0].runner, &None);
        }
    }
}
