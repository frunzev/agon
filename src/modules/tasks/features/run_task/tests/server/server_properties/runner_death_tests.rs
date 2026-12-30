use agon_modules::devices::ABANDONED_STEP_TIMEOUT;
use agon_modules::tasks::{
    RepositoryPatch, RunAssignment, RunEvent, RunnerTarget, StepStatus,
    requeue_abandoned_steps,
};
use agon_shared::ids::DeviceId;
use chrono::{DateTime, TimeDelta};
use proptest::prelude::*;

use crate::support::server_properties::claim_fixtures::{
    claim, pair_runners, queue_runs,
};
use crate::support::server_properties::fixtures::{
    create_account, create_project, heartbeat_with,
};
use crate::support::server_properties::follow_up_fixtures::{
    change_step_status, claim_assignment, send_person_message,
};
use crate::support::server_properties::run_fixtures::{
    ClaimedRun, post_events, start_claimed_run,
};
use crate::support::server_properties::test_client::{TestServer, block_on};

const MAXIMUM_SILENCE_SECONDS: i64 = 240;
const SESSION_NAME: &str = "session-on-the-dead-runner";
const PATCHED_REPOSITORY: &str = "github.com/acme/app";
const DEATH_CASES: u32 = 6;

async fn post_one_event(
    test: &TestServer,
    claimed: &ClaimedRun,
    event: RunEvent,
) {
    let (status, _run) =
        post_events(test, &claimed.holder, &claimed.run, vec![event]).await;
    assert!(status.is_success(), "{status}");
}

async fn tie_a_finished_step_to_its_runner(
    test: &TestServer,
    claimed: &ClaimedRun,
) {
    change_step_status(test, claimed, StepStatus::Running).await;
    let session = RunEvent::SessionStarted {
        session: SESSION_NAME.to_owned(),
        step_name: Some(claimed.run.steps[0].name.clone()),
    };
    post_one_event(test, claimed, session).await;
    change_step_status(test, claimed, StepStatus::Done).await;
    let owner = &claimed.account.owner;
    send_person_message(test, owner, &claimed.run, 0).await;
}

async fn claim_after_silence(
    test: &TestServer,
    claimed: &ClaimedRun,
    silent_seconds: i64,
) -> Option<RunAssignment> {
    test.clock.advance(TimeDelta::seconds(silent_seconds));
    let heartbeat = heartbeat_with(&[], 2, 0);
    test.post(&claimed.other, "/runners/heartbeat", &heartbeat)
        .await;
    requeue_abandoned_steps(&test.server, DateTime::UNIX_EPOCH)
        .expect("the requeue pass works");
    claim_assignment(test, &claimed.other).await
}

fn patch_strategy() -> impl Strategy<Value = Vec<RepositoryPatch>> {
    proptest::collection::vec("[a-z +-]{1,40}", 0..3).prop_map(|patches| {
        let mut changes = Vec::new();
        for (position, patch) in patches.into_iter().enumerate() {
            changes.push(RepositoryPatch {
                address: format!("{PATCHED_REPOSITORY}{position}"),
                patch,
                saved_by: Some(DeviceId(format!("runner-{position}"))),
            });
        }
        changes
    })
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(DEATH_CASES))]

    #[test]
    fn test_requeue_abandoned_steps_property_unties_a_silent_runners_step(
        silent_seconds in 0..MAXIMUM_SILENCE_SECONDS,
    ) {
        let test = TestServer::start();
        let other_claim = block_on(async {
            let claimed = start_claimed_run(&test).await;
            tie_a_finished_step_to_its_runner(&test, &claimed).await;
            claim_after_silence(&test, &claimed, silent_seconds).await
        });

        let is_silent =
            TimeDelta::seconds(silent_seconds) > ABANDONED_STEP_TIMEOUT;
        prop_assert_eq!(other_claim.is_some(), is_silent);
        if let Some(assignment) = other_claim {
            prop_assert!(assignment.follow_up.is_some());
            prop_assert_eq!(assignment.run.agent_session, None);
        }
    }

    #[test]
    fn test_leave_lost_runner_property_only_started_work_leaves_its_choice(
        silent_seconds in 0..MAXIMUM_SILENCE_SECONDS,
        is_started in any::<bool>(),
    ) {
        let test = TestServer::start();
        let moved_work = block_on(async {
            let account = create_account(&test).await;
            let project = create_project(&test, &account).await;
            let runners = pair_runners(&test, &account, 2, 1).await;
            let chosen = RunnerTarget::SpecificRunner {
                device_id: runners[0].device_id(),
            };
            queue_runs(&test, &account, project.id, &chosen, 1).await;
            if is_started {
                claim(&test, &runners[0]).await;
            }
            test.clock.advance(TimeDelta::seconds(silent_seconds));
            let heartbeat = heartbeat_with(&[], 1, 0);
            test.post(&runners[1], "/runners/heartbeat", &heartbeat).await;
            requeue_abandoned_steps(&test.server, DateTime::UNIX_EPOCH)
                .expect("the requeue pass works");
            claim(&test, &runners[1]).await.assignment
        });

        let is_silent =
            TimeDelta::seconds(silent_seconds) > ABANDONED_STEP_TIMEOUT;
        prop_assert_eq!(moved_work.is_some(), is_started && is_silent);
    }

    #[test]
    fn test_claim_next_run_property_hands_over_the_saved_unfinished_work(
        changes in patch_strategy(),
    ) {
        let test = TestServer::start();
        let silent_seconds = ABANDONED_STEP_TIMEOUT.num_seconds() + 1;
        let other_claim = block_on(async {
            let claimed = start_claimed_run(&test).await;
            change_step_status(&test, &claimed, StepStatus::Running).await;
            let saved = RunEvent::UnfinishedWorkSaved {
                step_name: claimed.run.steps[0].name.clone(),
                changes: changes.clone(),
            };
            post_one_event(&test, &claimed, saved).await;
            claim_after_silence(&test, &claimed, silent_seconds).await
        });

        let assignment = other_claim.expect("the other runner gets the step");
        prop_assert_eq!(assignment.unfinished_work, changes);
    }
}
