use agon_modules::devices::ABANDONED_STEP_TIMEOUT;
use agon_modules::tasks::{
    RunAssignment, RunEvent, RunStatus, StepStatus, requeue_abandoned_steps,
};
use agon_shared::encryption::DeviceIdentity;
use axum::http::StatusCode;
use chrono::{DateTime, TimeDelta};
use proptest::collection::vec;
use proptest::prelude::*;

use crate::server::chat_follow_up_properties::desk_parts::{
    desk_move_strategy, desk_workflow_strategy,
};
use crate::server::chat_follow_up_properties::session_desk::SessionDesk;
use crate::support::server_properties::fixtures::{
    heartbeat_with, send_heartbeat,
};
use crate::support::server_properties::follow_up_fixtures::{
    change_step_status, claim_assignment, send_person_message,
};
use crate::support::server_properties::run_fixtures::{
    ClaimedRun, post_events, start_claimed_run,
};
use crate::support::server_properties::run_requests::{cancel_run, retry_run};
use crate::support::server_properties::test_client::{TestServer, block_on};

const DESK_CASES: u32 = 16;
const HOME_CASES: u32 = 8;
const MOST_COMPUTERS: u8 = 2;
const MOST_MOVES: usize = 32;
const MOST_STOPS: usize = 3;
const MOST_EXTRA_SECONDS: i64 = 600;
const RUNNER_SLOTS: u32 = 2;
const SESSION_NAME: &str = "session-at-home";

#[derive(Clone, Copy, Debug)]
enum Waking {
    Message,
    Retry,
}

fn waking_strategy() -> impl Strategy<Value = Waking> {
    prop_oneof![Just(Waking::Message), Just(Waking::Retry)]
}

async fn wake_after_a_talk(
    test: &TestServer,
    claimed: &ClaimedRun,
    step_name: Option<String>,
) {
    let talking = RunEvent::SessionStarted {
        session: SESSION_NAME.to_owned(),
        step_name,
    };
    change_step_status(test, claimed, StepStatus::Running).await;
    let (status, _run) =
        post_events(test, &claimed.holder, &claimed.run, vec![talking]).await;
    assert_eq!(status, StatusCode::OK);
    change_step_status(test, claimed, StepStatus::Done).await;
    let owner = &claimed.account.owner;
    send_person_message(test, owner, &claimed.run, 0).await;
}

async fn claim_with_free_slots(
    test: &TestServer,
    runner: &DeviceIdentity,
) -> Option<RunAssignment> {
    let heartbeat = heartbeat_with(&[], RUNNER_SLOTS, 0);
    send_heartbeat(test, runner, &heartbeat).await;
    claim_assignment(test, runner).await
}

async fn stop_and_wake(test: &TestServer, claimed: &ClaimedRun, by: Waking) {
    let ClaimedRun { account, run, .. } = claimed;
    let stopped = cancel_run(test, account, run).await;
    assert_eq!(stopped.status, StatusCode::OK, "{stopped:?}");
    match by {
        Waking::Message => {
            send_person_message(test, &account.owner, run, 1).await;
        }
        Waking::Retry => {
            let retried = retry_run(test, account, run).await;
            assert_eq!(retried.status, StatusCode::OK, "{retried:?}");
        }
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(DESK_CASES))]

    #[test]
    fn test_show_own_session_property_each_step_goes_on_with_its_own_talk(
        workflow in desk_workflow_strategy(),
        computer_count in 1..=MOST_COMPUTERS,
        desk_moves in vec(desk_move_strategy(), 1..MOST_MOVES),
    ) {
        let test = TestServer::start();
        let last_status = block_on(async {
            let mut desk =
                SessionDesk::open(&test, workflow, computer_count).await;
            for desk_move in desk_moves {
                desk.play(desk_move).await?;
            }
            desk.finish_all().await
        })?;

        prop_assert_eq!(last_status, RunStatus::Done);
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(HOME_CASES))]

    #[test]
    fn test_retry_run_record_property_a_follow_up_keeps_its_computer(
        names_its_step in any::<bool>(),
        has_begun in any::<bool>(),
        wakings in vec(waking_strategy(), 1..=MOST_STOPS),
    ) {
        let test = TestServer::start();
        let (other_claim, holder_claim) = block_on(async {
            let claimed = start_claimed_run(&test).await;
            let step_name = claimed.run.steps[0].name.clone();
            let named_step = names_its_step.then_some(step_name);
            wake_after_a_talk(&test, &claimed, named_step).await;
            for waking in wakings {
                let taken =
                    claim_with_free_slots(&test, &claimed.holder).await;
                assert!(taken.is_some(), "its computer takes the step");
                if has_begun {
                    let status = StepStatus::Running;
                    change_step_status(&test, &claimed, status).await;
                }
                stop_and_wake(&test, &claimed, waking).await;
            }
            let other_claim = claim_assignment(&test, &claimed.other).await;
            let holder_claim =
                claim_with_free_slots(&test, &claimed.holder).await;
            (other_claim, holder_claim)
        });

        prop_assert!(other_claim.is_none(), "{:?}", other_claim);
        let holder_claim = holder_claim.expect("its computer goes on");
        prop_assert!(holder_claim.follow_up.is_some());
        let session = holder_claim.run.agent_session;
        prop_assert_eq!(session.as_deref(), Some(SESSION_NAME));
    }

    #[test]
    fn test_show_own_session_property_a_released_step_talks_on_at_home(
        returns_home in any::<bool>(),
        extra_seconds in 1..=MOST_EXTRA_SECONDS,
    ) {
        let test = TestServer::start();
        let released_claim = block_on(async {
            let claimed = start_claimed_run(&test).await;
            let step_name = claimed.run.steps[0].name.clone();
            wake_after_a_talk(&test, &claimed, Some(step_name)).await;
            let silence = TimeDelta::seconds(extra_seconds);
            test.clock.advance(ABANDONED_STEP_TIMEOUT + silence);
            let heartbeat = heartbeat_with(&[], RUNNER_SLOTS, 0);
            send_heartbeat(&test, &claimed.other, &heartbeat).await;
            requeue_abandoned_steps(&test.server, DateTime::UNIX_EPOCH)
                .expect("the requeue pass works");
            if returns_home {
                test.clock.advance(ABANDONED_STEP_TIMEOUT);
                claim_with_free_slots(&test, &claimed.holder).await
            } else {
                claim_assignment(&test, &claimed.other).await
            }
        });

        let released_claim = released_claim.expect("the step is taken");
        prop_assert!(released_claim.follow_up.is_some());
        let session = released_claim.run.agent_session;
        let own_session = returns_home.then_some(SESSION_NAME);
        prop_assert_eq!(session.as_deref(), own_session);
    }
}
