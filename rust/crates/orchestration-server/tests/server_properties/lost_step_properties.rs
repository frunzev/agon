use orchestration_api::work::RunEvent;
use orchestration_core::identifiers::DeviceId;
use orchestration_core::run::{RunStatus, StepStatus};
use orchestration_core::workflow::{StepKind, Workflow};
use orchestration_security::identity::DeviceIdentity;
use orchestration_server::RunRecord;
use proptest::prelude::*;

use crate::branching_fixtures::{
    branching_workflow, claim_and_finish, claim_step, start_branching_run,
};
use crate::device_role_fixtures::read_state;
use crate::fixtures::{heartbeat_with, send_heartbeat};
use crate::follow_up_fixtures::{
    active_step_status_strategy, change_step_status, claim_assignment,
    end_run, run_ending_strategy,
};
use crate::run_fixtures::{ClaimedRun, post_events, start_claimed_run};
use crate::test_client::{TestServer, block_on};

const RUNNER_SLOTS: u32 = 2;
pub const FORK_SLOTS: u32 = 4;
const SESSION_NAME: &str = "session-before-the-crash";
pub const FIRST_STEP: &str = "start";

fn read_record(test: &TestServer, claimed: &ClaimedRun) -> RunRecord {
    read_state(test).runs[&claimed.run.id].clone()
}

async fn start_working_run(
    test: &TestServer,
    status: StepStatus,
) -> ClaimedRun {
    let claimed = start_claimed_run(test).await;
    let session = RunEvent::SessionStarted {
        session: SESSION_NAME.to_owned(),
    };
    let events = vec![session];
    let (posted, _run) =
        post_events(test, &claimed.holder, &claimed.run, events).await;
    assert!(posted.is_success(), "{posted}");
    change_step_status(test, &claimed, status).await;
    claimed
}

struct HeartbeatPlan {
    slots_busy: u32,
    count: usize,
    pick_sender: fn(&ClaimedRun) -> &DeviceIdentity,
}

fn read_around_heartbeats(
    status: StepStatus,
    plan: &HeartbeatPlan,
) -> (RunRecord, RunRecord) {
    let test = TestServer::start();
    block_on(async {
        let claimed = start_working_run(&test, status).await;
        let before = read_record(&test, &claimed);
        let heartbeat = heartbeat_with(&[], RUNNER_SLOTS, plan.slots_busy);
        let sender = (plan.pick_sender)(&claimed);
        for _ in 0..plan.count {
            send_heartbeat(&test, sender, &heartbeat).await;
        }
        (before, read_record(&test, &claimed))
    })
}

pub fn fork_workflow() -> Workflow {
    branching_workflow(
        &[
            (FIRST_STEP, StepKind::Agent),
            ("left", StepKind::Agent),
            ("right", StepKind::Agent),
        ],
        &[(0, 1, None, None), (0, 2, None, None)],
    )
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(12))]

    #[test]
    fn test_requeue_steps_lost_by_property_an_idle_holder_lost_its_step(
        status in active_step_status_strategy(),
    ) {
        let test = TestServer::start();
        let claimed = block_on(async {
            let claimed = start_working_run(&test, status).await;
            let heartbeat = heartbeat_with(&[], RUNNER_SLOTS, 0);
            send_heartbeat(&test, &claimed.holder, &heartbeat).await;
            claimed
        });

        let record = read_record(&test, &claimed);
        let step = &record.run.steps[0];
        let holder_id = claimed.holder.device_id();
        prop_assert_eq!(step.status, StepStatus::Waiting);
        prop_assert_eq!(&step.runner, &None);
        prop_assert_eq!(step.started_at, None);
        prop_assert_eq!(record.run.status, RunStatus::Queued);
        prop_assert_eq!(record.pinned_steps.get(&step.name), Some(&holder_id));
        prop_assert!(record.run_tokens.is_empty());
        let session = record.run.agent_session.as_deref();
        prop_assert_eq!(session, Some(SESSION_NAME));
    }

    #[test]
    fn test_requeue_steps_lost_by_property_only_the_same_runner_resumes(
        status in active_step_status_strategy(),
        other_attempts in 0_usize..3,
    ) {
        let test = TestServer::start();
        let (claimed, refused, resumed) = block_on(async {
            let claimed = start_working_run(&test, status).await;
            let heartbeat = heartbeat_with(&[], RUNNER_SLOTS, 0);
            send_heartbeat(&test, &claimed.holder, &heartbeat).await;
            let mut refused = Vec::new();
            for _ in 0..other_attempts {
                refused.push(claim_assignment(&test, &claimed.other).await);
            }
            let resumed = claim_assignment(&test, &claimed.holder).await;
            (claimed, refused, resumed)
        });

        prop_assert!(refused.iter().all(Option::is_none));
        let resumed = resumed
            .ok_or_else(|| TestCaseError::fail("the step was not resumed"))?;
        prop_assert_eq!(resumed.run.id, claimed.run.id);
        let session = resumed.run.agent_session.as_deref();
        prop_assert_eq!(session, Some(SESSION_NAME));
    }

    #[test]
    fn test_requeue_steps_lost_by_property_a_busy_holder_keeps_its_step(
        status in active_step_status_strategy(),
        slots_busy in 1..=RUNNER_SLOTS,
        heartbeat_count in 1_usize..4,
    ) {
        let plan = HeartbeatPlan {
            slots_busy,
            count: heartbeat_count,
            pick_sender: |claimed| &claimed.holder,
        };
        let (before, after) = read_around_heartbeats(status, &plan);

        prop_assert_eq!(after, before);
    }

    #[test]
    fn test_requeue_steps_lost_by_property_other_runners_change_nothing(
        status in active_step_status_strategy(),
        slots_busy in 0..=RUNNER_SLOTS,
    ) {
        let plan = HeartbeatPlan {
            slots_busy,
            count: 1,
            pick_sender: |claimed| &claimed.other,
        };
        let (before, after) = read_around_heartbeats(status, &plan);

        prop_assert_eq!(after, before);
    }

    #[test]
    fn test_requeue_steps_lost_by_property_finished_runs_stay_finished(
        ending in run_ending_strategy(),
    ) {
        let test = TestServer::start();
        let (before, after) = block_on(async {
            let claimed =
                start_working_run(&test, StepStatus::Running).await;
            end_run(&test, &claimed, ending).await;
            let before = read_record(&test, &claimed);
            let heartbeat = heartbeat_with(&[], RUNNER_SLOTS, 0);
            send_heartbeat(&test, &claimed.holder, &heartbeat).await;
            (before, read_record(&test, &claimed))
        });

        prop_assert_eq!(after, before);
    }

    #[test]
    fn test_release_steps_property_only_the_held_steps_are_released(
        claim_count in 0_usize..3,
    ) {
        let test = TestServer::start();
        let (before, after, mut claimed_steps, runner_id) = block_on(async {
            let workflow = fork_workflow();
            let started =
                start_branching_run(&test, workflow, 1, FORK_SLOTS).await;
            let runner = &started.runners[0];
            claim_and_finish(&test, runner, FIRST_STEP, None).await;
            let mut claimed_steps = Vec::new();
            for _ in 0..claim_count {
                let assignment = claim_step(&test, runner).await;
                claimed_steps.extend(assignment.map(|found| found.step_name));
            }
            let before = read_state(&test).runs[&started.run.id].clone();
            let heartbeat = heartbeat_with(&[], FORK_SLOTS, 0);
            send_heartbeat(&test, runner, &heartbeat).await;
            let after = read_state(&test).runs[&started.run.id].clone();
            (before, after, claimed_steps, runner.device_id())
        });

        let pinned_steps: Vec<(String, DeviceId)> =
            after.pinned_steps.clone().into_iter().collect();
        let mut expected_pins = Vec::new();
        claimed_steps.sort();
        for step_name in &claimed_steps {
            expected_pins.push((step_name.clone(), runner_id.clone()));
        }
        prop_assert_eq!(pinned_steps, expected_pins);
        let step_pairs = before.run.steps.iter().zip(after.run.steps);
        for (old_step, new_step) in step_pairs {
            if claimed_steps.contains(&old_step.name) {
                prop_assert_eq!(new_step.runner, None);
                prop_assert_eq!(new_step.status, StepStatus::Waiting);
            } else {
                prop_assert_eq!(&new_step, old_step);
            }
        }
    }
}
