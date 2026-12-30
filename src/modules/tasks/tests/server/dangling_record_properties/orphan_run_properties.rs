use agon_modules::devices::ABANDONED_STEP_TIMEOUT;
use agon_modules::tasks::{
    RunEvent, RunStatus, StepStatus, requeue_abandoned_steps,
};
use axum::http::StatusCode;
use chrono::TimeDelta;
use proptest::prelude::*;

use crate::support::server_properties::deletion_fixtures::read_last_audit_event;
use crate::support::server_properties::run_fixtures::{
    post_events, start_claimed_run,
};
use crate::support::server_properties::saved_state::restart_after_change;
use crate::support::server_properties::test_client::{TestServer, block_on};

const ORPHAN_CASES: u32 = 6;
const MOST_EXTRA_SECONDS: i64 = 10_000;

fn finished_status() -> impl Strategy<Value = RunStatus> {
    prop_oneof![
        Just(RunStatus::Cancelled),
        Just(RunStatus::Failed),
        Just(RunStatus::Done),
    ]
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(ORPHAN_CASES))]

    #[test]
    fn test_requeue_abandoned_steps_property_an_orphan_run_is_released(
        extra_seconds in 1..MOST_EXTRA_SECONDS,
    ) {
        let test = TestServer::start();
        let claimed = block_on(start_claimed_run(&test));
        let restarted = restart_after_change(&test, |state| {
            state.tasks.clear();
        });
        let silence =
            ABANDONED_STEP_TIMEOUT + TimeDelta::seconds(extra_seconds);
        let watching_since = restarted.now();
        restarted.clock.advance(silence);

        let released_count =
            requeue_abandoned_steps(&restarted.server, watching_since)?;
        let event =
            block_on(read_last_audit_event(&restarted, &claimed.account));

        prop_assert_eq!(released_count, 1);
        let state = restarted.server.snapshot_state()?;
        let released = &state.runs[&claimed.run.id].run;
        let step = &released.steps[0];
        prop_assert_eq!(&step.runner, &None);
        prop_assert_eq!(step.status, StepStatus::Waiting);
        prop_assert_eq!(
            event,
            format!(
                "Put step {} of {} #{} back to the queue",
                step.name, released.id.0, released.number
            )
        );
    }

    #[test]
    fn test_finish_held_steps_property_an_ended_run_is_never_finished_again(
        status in finished_status(),
    ) {
        let test = TestServer::start();
        let claimed = block_on(start_claimed_run(&test));
        let run_id = claimed.run.id;
        let restarted = restart_after_change(&test, |state| {
            let record = state.runs.get_mut(&run_id).expect("a stored run");
            record.run.status = status;
        });
        let state_before = restarted.server.snapshot_state()?;

        let (response_status, _run) = block_on(post_events(
            &restarted,
            &claimed.holder,
            &claimed.run,
            vec![RunEvent::Finished],
        ));

        prop_assert_eq!(response_status, StatusCode::CONFLICT);
        prop_assert_eq!(restarted.server.snapshot_state()?, state_before);
    }
}
