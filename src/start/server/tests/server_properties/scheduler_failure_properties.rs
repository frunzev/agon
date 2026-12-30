use std::fs;
use std::sync::Arc;
use std::time::Duration;

use agon_modules::devices::{
    STANDARD_SERVER_TIMINGS, Server, ServerSettings, ServerTimings,
    SharedServer, report_machine_outages,
};
use agon_modules::tasks::{
    RunnerTarget, Schedule, StepStatus, TaskStart, run_scheduler,
    start_due_jobs,
};
use agon_shared::answering::ServerError;
use agon_shared::clock::Clock;
use axum::http::StatusCode;
use chrono::TimeDelta;
use proptest::prelude::*;
use tokio::time::timeout;

use crate::support::server_properties::claim_fixtures::create_silent_runner;
use crate::support::server_properties::fixtures::{
    create_project, heartbeat_with, one_agent_task, save_task, send_heartbeat,
};
use crate::support::server_properties::requeue_fixtures::revoke_runner;
use crate::support::server_properties::run_fixtures::start_claimed_run;
use crate::support::server_properties::saved_state::{
    block_attached_files, block_state_file,
};
use crate::support::server_properties::test_client::{
    TEST_LONG_POLL_TIMEOUT, TEST_PUBLIC_ADDRESS, TestServer, block_on,
};

const FAILURE_CASES: u32 = 4;
const MINUTES_PER_HOUR: u32 = 60;
const RUNNER_SLOTS: u32 = 1;
const MOST_EXTRA_SECONDS: i64 = 180;
const SHORT_SCHEDULER_INTERVAL: Duration = Duration::from_millis(5);
const SCHEDULER_WATCH_TIME: Duration = Duration::from_millis(200);

async fn leave_work(test: &TestServer, minute: u32) {
    let claimed = start_claimed_run(test).await;
    let revocation =
        revoke_runner(test, &claimed.account, &claimed.holder).await;
    assert_eq!(revocation, StatusCode::OK);
    let project = create_project(test, &claimed.account).await;
    let target = RunnerTarget::AnyFreeRunner;
    let schedule = Some(Schedule::Hour { minute });
    let job = one_agent_task(project.id, target, schedule);
    save_task(test, &claimed.account, job, TaskStart::Later).await;
}

fn open_impatient_server(test: &TestServer) -> SharedServer {
    let settings = ServerSettings {
        data_directory: test.directory.path().to_path_buf(),
        public_address: TEST_PUBLIC_ADDRESS.to_owned(),
        long_poll_timeout: TEST_LONG_POLL_TIMEOUT,
        timings: ServerTimings {
            scheduler_interval: SHORT_SCHEDULER_INTERVAL,
            ..STANDARD_SERVER_TIMINGS
        },
    };
    let clock: Arc<dyn Clock> = test.clock.clone();
    let server = Server::open(settings, clock).expect("the server opens");
    Arc::new(server)
}

fn open_server_with_due_work(test: &TestServer, minute: u32) -> SharedServer {
    block_on(leave_work(test, minute));
    let server = open_impatient_server(test);
    test.clock.advance(TimeDelta::hours(1));
    server
}

fn watch_scheduler(server: &SharedServer) -> bool {
    let scheduling = run_scheduler(Arc::clone(server));
    let watched =
        block_on(async { timeout(SCHEDULER_WATCH_TIME, scheduling).await });
    watched.is_err()
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(FAILURE_CASES))]

    #[test]
    fn test_run_scheduler_property_a_backup_starts_nothing(
        minute in 0..MINUTES_PER_HOUR,
    ) {
        let test = TestServer::start();
        let server = open_server_with_due_work(&test, minute);
        server.step_down()?;
        let state_before = server.snapshot_state()?;

        let kept_running = watch_scheduler(&server);
        let started = start_due_jobs(&server);

        prop_assert!(kept_running);
        prop_assert_eq!(started, Err(ServerError::NotActive));
        prop_assert_eq!(server.snapshot_state()?, state_before);
    }

    #[test]
    fn test_run_scheduler_property_failed_saves_are_made_up_for_later(
        minute in 0..MINUTES_PER_HOUR,
    ) {
        let test = TestServer::start();
        let server = open_server_with_due_work(&test, minute);
        let state_before = server.snapshot_state()?;
        let state_path = block_state_file(&test);

        let started = start_due_jobs(&server);
        let kept_running = watch_scheduler(&server);

        prop_assert!(matches!(started, Err(ServerError::Storage(_))));
        prop_assert!(kept_running);
        prop_assert_eq!(server.snapshot_state()?, state_before);

        fs::remove_dir(&state_path)?;
        prop_assert!(watch_scheduler(&server));

        let state = server.snapshot_state()?;
        prop_assert_eq!(state.runs.len(), 2);
        for record in state.runs.values() {
            let step = &record.run.steps[0];
            prop_assert_eq!(step.status, StepStatus::Waiting);
            prop_assert_eq!(&step.runner, &None);
        }
    }

    #[test]
    fn test_run_scheduler_property_an_unsaved_return_is_reported_later(
        extra_seconds in 1..MOST_EXTRA_SECONDS,
    ) {
        let test = TestServer::start();
        let started_at = test.now();
        let runner = block_on(create_silent_runner(&test, extra_seconds));
        report_machine_outages(&test.server, started_at)?;
        let heartbeat = heartbeat_with(&[], RUNNER_SLOTS, 0);
        block_on(send_heartbeat(&test, &runner, &heartbeat));
        let state_before = test.server.snapshot_state()?;
        let state_path = block_state_file(&test);

        let reported = report_machine_outages(&test.server, started_at);
        let kept_running = watch_scheduler(&test.server);

        prop_assert!(matches!(reported, Err(ServerError::Storage(_))));
        prop_assert!(kept_running);
        prop_assert!(
            state_before.offline_devices.contains(&runner.device_id())
        );
        prop_assert_eq!(test.server.snapshot_state()?, state_before);

        fs::remove_dir(&state_path)?;
        prop_assert!(watch_scheduler(&test.server));

        let state = test.server.snapshot_state()?;
        prop_assert!(state.offline_devices.is_empty());
    }

    #[test]
    fn test_run_scheduler_property_unremovable_files_hold_back_no_job(
        minute in 0..MINUTES_PER_HOUR,
    ) {
        let test = TestServer::start();
        block_attached_files(&test);
        let server = open_server_with_due_work(&test, minute);

        prop_assert!(watch_scheduler(&server));

        prop_assert_eq!(server.snapshot_state()?.runs.len(), 2);
    }
}
