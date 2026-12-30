use std::future::Future;
use std::sync::Arc;

use agon_modules::devices::{ABANDONED_STEP_TIMEOUT, SCHEDULER_INTERVAL};
use agon_modules::tasks::{RunnerTarget, run_scheduler};
use chrono::TimeDelta;
use proptest::prelude::*;
use tokio::time::sleep;

use crate::support::server_properties::claim_fixtures::{
    claim, hold_runs, pair_runners, queue_runs,
};
use crate::support::server_properties::fixtures::create_project;
use crate::support::server_properties::server_group_fixtures::{
    GroupFixture, copy_to_backup, start_group, term_for,
};
use crate::support::server_properties::test_client::{TestServer, block_on};

const WATCH_CASES: u32 = 6;
const LONGEST_REST_HOURS: i64 = 48;
const LONGEST_REST_SECONDS: i64 = LONGEST_REST_HOURS * 3600;
const LONGEST_SILENCE_SECONDS: i64 = 240;
const LONGEST_TIME_STEP: TimeDelta = TimeDelta::seconds(5);
const RUNNER_SLOTS: u32 = 3;
const MOST_HELD_RUNS: usize = 3;
const TAKEOVER_TERM_NUMBER: u64 = 2;

async fn start_group_with_held_runs(run_count: usize) -> GroupFixture {
    let fixture = start_group().await;
    let GroupFixture {
        active, account, ..
    } = &fixture;
    let runners = pair_runners(active, account, 1, RUNNER_SLOTS).await;
    let project = create_project(active, account).await;
    let target = RunnerTarget::AnyFreeRunner;
    queue_runs(active, account, project.id, &target, run_count).await;
    for _position in 0..run_count {
        let claimed = claim(active, &runners[0]).await;
        assert!(claimed.assignment.is_some());
    }
    copy_to_backup(&fixture).await.expect("the backup copies");
    fixture
}

fn has_held_step(test: &TestServer) -> bool {
    let state = test.server.snapshot_state().expect("the state is readable");
    state
        .runs
        .values()
        .any(|record| record.run.steps[0].runner.is_some())
}

fn run_in_simulated_time<Work: Future>(work: Work) -> Work::Output {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_time()
        .start_paused(true)
        .build()
        .expect("the simulated time starts");
    runtime.block_on(work)
}

async fn pass_time(test: &TestServer, duration: TimeDelta) {
    let mut remaining = duration;
    while remaining > TimeDelta::zero() {
        let step = remaining.min(LONGEST_TIME_STEP);
        sleep(step.to_std().expect("time goes forward")).await;
        test.clock.advance(step);
        remaining -= step;
    }
}

async fn are_steps_released(
    test: &TestServer,
    time_asleep: TimeDelta,
    silence: TimeDelta,
) -> bool {
    let scheduling = tokio::spawn(run_scheduler(Arc::clone(&test.server)));
    sleep(SCHEDULER_INTERVAL).await;
    test.clock.advance(time_asleep);
    pass_time(test, silence).await;
    sleep(SCHEDULER_INTERVAL).await;
    scheduling.abort();
    !has_held_step(test)
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(WATCH_CASES))]

    #[test]
    fn test_run_scheduler_property_a_takeover_waits_for_the_runners(
        hours_as_backup in 1..LONGEST_REST_HOURS,
        silent_seconds in 0..LONGEST_SILENCE_SECONDS,
        run_count in 1..=MOST_HELD_RUNS,
    ) {
        let fixture = block_on(start_group_with_held_runs(run_count));
        let backup = &fixture.backup;
        backup.clock.advance(TimeDelta::hours(hours_as_backup));
        let term =
            term_for(&fixture.backup_device, backup, TAKEOVER_TERM_NUMBER);
        backup.server.take_over(&term)?;
        let silence = TimeDelta::seconds(silent_seconds);
        prop_assert!(has_held_step(backup));

        let are_released = run_in_simulated_time(are_steps_released(
            backup,
            TimeDelta::zero(),
            silence,
        ));

        prop_assert_eq!(are_released, silence > ABANDONED_STEP_TIMEOUT);
    }

    #[test]
    fn test_run_scheduler_property_a_returning_server_waits_for_the_runners(
        hours_as_backup in 1..LONGEST_REST_HOURS,
        silent_seconds in 0..LONGEST_SILENCE_SECONDS,
        run_count in 1..=MOST_HELD_RUNS,
    ) {
        let fixture = block_on(start_group_with_held_runs(run_count));
        let returning = &fixture.active;
        returning.server.step_down()?;
        returning.clock.advance(TimeDelta::hours(hours_as_backup));
        returning.server.resume_as_active()?;
        let silence = TimeDelta::seconds(silent_seconds);
        prop_assert!(has_held_step(returning));

        let are_released = run_in_simulated_time(are_steps_released(
            returning,
            TimeDelta::zero(),
            silence,
        ));

        prop_assert_eq!(are_released, silence > ABANDONED_STEP_TIMEOUT);
    }

    #[test]
    fn test_run_scheduler_property_a_woken_server_waits_for_the_runners(
        seconds_asleep in 0..LONGEST_REST_SECONDS,
        run_count in 1..=MOST_HELD_RUNS,
    ) {
        let test = TestServer::start();
        block_on(hold_runs(&test, RUNNER_SLOTS, run_count));
        let time_asleep = TimeDelta::seconds(seconds_asleep);
        prop_assert!(has_held_step(&test));

        let are_released = run_in_simulated_time(are_steps_released(
            &test,
            time_asleep,
            TimeDelta::zero(),
        ));

        prop_assert!(!are_released);
    }
}
