use agon_modules::devices::{DeviceRole, RUNNER_PRESENCE_TIMEOUT};
use agon_modules::tasks::{
    RUNNER_CLAIM, RUNNERS, RunnerTarget, StepStatus, requeue_abandoned_steps,
};
use agon_shared::encryption::DeviceIdentity;
use axum::http::StatusCode;
use chrono::TimeDelta;
use proptest::prelude::*;

use crate::support::server_properties::claim_fixtures::{
    claim, pair_runners, queue_runs,
};
use crate::support::server_properties::device_role_fixtures::change_role;
use crate::support::server_properties::fixtures::{
    create_account, create_project, heartbeat_with, send_heartbeat,
};
use crate::support::server_properties::follow_up_fixtures::{
    change_step_status, send_person_message,
};
use crate::support::server_properties::run_fixtures::{
    requeue_then_claim_by_other, start_claimed_run,
};
use crate::support::server_properties::test_client::{TestServer, block_on};

const WORKING_CASES: u32 = 16;
const RUNNER_COUNT: u8 = 2;
const FEW_SLOTS: u32 = 1;
const MANY_SLOTS: u32 = 4;
const BUSY_SLOTS: u32 = 1;
const LONGEST_SILENCE_SECONDS: i64 = 120;
const PAUSE_COUNT: usize = 4;
const PAUSE: TimeDelta = TimeDelta::seconds(50);

#[derive(Clone, Copy, Debug, PartialEq)]
enum Sign {
    Nothing,
    AppRequest,
    RefusedClaim,
    BusyHeartbeat,
    AcceptedClaim,
}

impl Sign {
    fn shows_work(self) -> bool {
        matches!(self, Self::BusyHeartbeat | Self::AcceptedClaim)
    }

    async fn send(self, test: &TestServer, runner: &DeviceIdentity) {
        match self {
            Self::Nothing => {}
            Self::AppRequest => {
                let answer = test.get(runner, RUNNERS).await;
                assert_eq!(answer.status, StatusCode::OK);
            }
            Self::RefusedClaim => {
                let answer = test.post_empty(runner, RUNNER_CLAIM).await;
                assert_eq!(answer.status, StatusCode::UNPROCESSABLE_ENTITY);
            }
            Self::BusyHeartbeat => {
                let heartbeat = heartbeat_with(&[], MANY_SLOTS, BUSY_SLOTS);
                send_heartbeat(test, runner, &heartbeat).await;
            }
            Self::AcceptedClaim => {
                let answer = claim(test, runner).await;
                assert!(answer.assignment.is_none());
            }
        }
    }
}

fn any_sign() -> impl Strategy<Value = Sign> {
    prop_oneof![
        Just(Sign::Nothing),
        Just(Sign::AppRequest),
        Just(Sign::RefusedClaim),
        Just(Sign::BusyHeartbeat),
        Just(Sign::AcceptedClaim),
    ]
}

async fn is_given_to_the_smaller_runner(
    larger_runner_sign: Sign,
    silence: TimeDelta,
) -> bool {
    let test = TestServer::start();
    let account = create_account(&test).await;
    let project = create_project(&test, &account).await;
    let runners = pair_runners(&test, &account, RUNNER_COUNT, FEW_SLOTS).await;
    let larger_runner = &runners[0];
    let smaller_runner = &runners[1];
    let idle = heartbeat_with(&[], MANY_SLOTS, 0);
    send_heartbeat(&test, larger_runner, &idle).await;

    larger_runner_sign.send(&test, larger_runner).await;
    test.clock.advance(silence);
    let target = RunnerTarget::AnyFreeRunner;
    queue_runs(&test, &account, project.id, &target, 1).await;
    claim(&test, smaller_runner).await.assignment.is_some()
}

async fn count_released_steps(holder_sign: Sign, other_sign: Sign) -> usize {
    let test = TestServer::start();
    let claimed = start_claimed_run(&test).await;
    let watching_since = test.now();
    for _pause in 0..PAUSE_COUNT {
        test.clock.advance(PAUSE);
        holder_sign.send(&test, &claimed.holder).await;
        other_sign.send(&test, &claimed.other).await;
    }
    requeue_abandoned_steps(&test.server, watching_since)
        .expect("the requeue pass works")
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(WORKING_CASES))]

    #[test]
    fn test_note_working_runner_property_only_a_working_runner_is_waited_for(
        larger_runner_sign in any_sign(),
        silent_seconds in 0..=LONGEST_SILENCE_SECONDS,
    ) {
        let silence = TimeDelta::seconds(silent_seconds);

        let is_given = block_on(is_given_to_the_smaller_runner(
            larger_runner_sign,
            silence,
        ));

        let is_waited_for = larger_runner_sign.shows_work()
            && silence <= RUNNER_PRESENCE_TIMEOUT;
        prop_assert_eq!(is_given, !is_waited_for);
    }

    #[test]
    fn test_watch_step_holders_property_an_open_app_waits_only_when_alone(
        holder_sign in any_sign(),
        other_sign in any_sign(),
    ) {
        let released_count =
            block_on(count_released_steps(holder_sign, other_sign));

        let is_silent = holder_sign == Sign::Nothing;
        let can_move = is_silent || other_sign.shows_work();
        let is_released = !holder_sign.shows_work() && can_move;
        prop_assert_eq!(released_count, usize::from(is_released));
    }

    #[test]
    fn test_runs_no_tasks_property_a_follow_up_leaves_a_client(
        is_written_before_the_change in any::<bool>(),
    ) {
        let test = TestServer::start();
        let (moved, run_id) = block_on(async {
            let claimed = start_claimed_run(&test).await;
            change_step_status(&test, &claimed, StepStatus::Done).await;
            let owner = &claimed.account.owner;
            if is_written_before_the_change {
                send_person_message(&test, owner, &claimed.run, 0).await;
            }
            let holder_id = claimed.holder.device_id();
            let role = DeviceRole::Client;
            let changed = change_role(&test, owner, &holder_id, role).await;
            assert_eq!(changed.status, StatusCode::OK, "{changed:?}");
            if !is_written_before_the_change {
                send_person_message(&test, owner, &claimed.run, 0).await;
            }

            let moved = requeue_then_claim_by_other(&test, &claimed).await;
            (moved, claimed.run.id)
        });

        prop_assert_eq!(moved, (1, Some(run_id)));
    }
}
