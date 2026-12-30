use std::fs;

use agon_modules::tasks::{RUNNER_HEARTBEAT, StepStatus};
use agon_shared::encryption::DeviceIdentity;
use axum::http::StatusCode;
use chrono::TimeDelta;
use proptest::prelude::*;

use crate::support::server_properties::claim_fixtures::hold_runs;
use crate::support::server_properties::fixtures::heartbeat_with;
use crate::support::server_properties::saved_state::{
    block_state_file, read_state, restart_after_change,
};
use crate::support::server_properties::test_client::{TestServer, block_on};

const UNSAVED_CASES: u32 = 6;
const RUNNER_SLOTS: u32 = 4;
const RESTART_SECONDS: i64 = 1;
const UNSAVED_RUN_COUNTS: std::ops::RangeInclusive<usize> = 1..=4;

#[derive(Debug)]
struct IdleHolder {
    test: TestServer,
    runner: DeviceIdentity,
}

impl IdleHolder {
    fn send_idle_heartbeat(&self) -> StatusCode {
        let heartbeat = heartbeat_with(&[], RUNNER_SLOTS, 0);
        let sending =
            self.test.post(&self.runner, RUNNER_HEARTBEAT, &heartbeat);
        block_on(sending).status
    }
}

fn restart_with_idle_holder(run_count: usize) -> IdleHolder {
    let test = TestServer::start();
    let (_account, runner) =
        block_on(hold_runs(&test, RUNNER_SLOTS, run_count));
    let restarted = restart_after_change(&test, |state| {
        for known_runner in state.runners.values_mut() {
            known_runner.slots_busy = 0;
        }
    });
    restarted.clock.advance(TimeDelta::seconds(RESTART_SECONDS));
    IdleHolder {
        test: restarted,
        runner,
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(UNSAVED_CASES))]

    #[test]
    fn test_requeue_steps_missing_in_property_an_unsaved_release_is_repeated(
        run_count in UNSAVED_RUN_COUNTS,
    ) {
        let holder = restart_with_idle_holder(run_count);
        let state_before = read_state(&holder.test);
        let state_path = block_state_file(&holder.test);

        let unsaved_status = holder.send_idle_heartbeat();

        prop_assert_eq!(unsaved_status, StatusCode::INTERNAL_SERVER_ERROR);
        prop_assert_eq!(read_state(&holder.test), state_before);

        fs::remove_dir(&state_path)?;
        prop_assert_eq!(holder.send_idle_heartbeat(), StatusCode::OK);

        for record in read_state(&holder.test).runs.values() {
            let step = &record.run.steps[0];
            prop_assert_eq!(step.status, StepStatus::Waiting);
            prop_assert_eq!(&step.runner, &None);
        }
    }
}
