use agon_modules::tasks::{RunStatus, StepStatus, is_step_finished};
use proptest::prelude::*;

use crate::approve_request::server::finished_run_properties::finished_run_support::{
    CancelledRun, WORK_STATUSES, cancel_while_asking,
};
use crate::support::server_properties::test_client::{TestServer, block_on};

fn cancel_on_fresh_server(work_status: StepStatus) -> CancelledRun {
    let test = TestServer::start();
    block_on(cancel_while_asking(&test, work_status))
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(6))]

    #[test]
    fn test_cancel_run_record_property_every_skip_records_its_end(
        work_status in prop::sample::select(&WORK_STATUSES[..]),
    ) {
        let cancelled_run = cancel_on_fresh_server(work_status);

        let cancelled = &cancelled_run.cancelled;
        prop_assert_eq!(cancelled.status, RunStatus::Cancelled);
        prop_assert!(cancelled.finished_at.is_some());
        let pairs = cancelled_run.before.steps.iter().zip(&cancelled.steps);
        for (before, after) in pairs {
            if !is_step_finished(before.status) {
                prop_assert_eq!(after.status, StepStatus::Skipped);
                prop_assert_eq!(after.finished_at, cancelled.finished_at);
                prop_assert_eq!(after.started_at, before.started_at);
                prop_assert_eq!(&after.runner, &before.runner);
            }
        }
    }
}
