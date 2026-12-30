use agon_modules::devices::RunRecord;
use agon_modules::tasks::{RunEvent, StepStatus};
use agon_modules::workflows::{StepKind, Workflow};
use agon_shared::encryption::DeviceIdentity;
use agon_shared::ids::DeviceId;
use proptest::prelude::*;

use crate::support::server_properties::branching_fixtures::{
    BranchingRun, branching_workflow, claim_and_finish, claim_step,
    start_branching_run,
};
use crate::support::server_properties::claim_fixtures::{
    claim_beside, list_held_steps,
};
use crate::support::server_properties::device_role_fixtures::read_state;
use crate::support::server_properties::fixtures::{
    heartbeat_with, send_heartbeat,
};
use crate::support::server_properties::follow_up_fixtures::{
    active_step_status_strategy, change_step_status,
};
use crate::support::server_properties::run_fixtures::{
    ClaimedRun, post_events, start_claimed_run,
};
use crate::support::server_properties::test_client::{TestServer, block_on};

const RUNNER_SLOTS: u32 = 2;
const FORK_SLOTS: u32 = 4;
const SESSION_NAME: &str = "session-before-the-crash";
const FIRST_STEP: &str = "start";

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
        step_name: None,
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

fn fork_workflow() -> Workflow {
    branching_workflow(
        &[
            (FIRST_STEP, StepKind::Agent),
            ("left", StepKind::Agent),
            ("right", StepKind::Agent),
        ],
        &[(0, 1, None, None), (0, 2, None, None)],
    )
}

pub async fn start_run_at_its_fork(test: &TestServer) -> BranchingRun {
    let started =
        start_branching_run(test, fork_workflow(), 1, FORK_SLOTS).await;
    claim_and_finish(test, &started.runners[0], FIRST_STEP, None).await;
    started
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(6))]

    #[test]
    fn test_receive_heartbeat_property_a_busy_holder_keeps_its_step(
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
    fn test_requeue_steps_missing_in_property_a_named_step_beside_it_stays(
        named_position in 0_usize..2,
    ) {
        let test = TestServer::start();
        let (before, after, named_step, given_step) = block_on(async {
            let started = start_run_at_its_fork(&test).await;
            let runner = &started.runners[0];
            claim_step(&test, runner).await;
            claim_step(&test, runner).await;

            let named = list_held_steps(&test, runner).remove(named_position);
            let before = read_state(&test).runs[&started.run.id].clone();
            let answer =
                claim_beside(&test, runner, std::slice::from_ref(&named))
                    .await;
            let after = read_state(&test).runs[&started.run.id].clone();
            let given_step = answer.assignment.map(|given| given.step_name);
            (before, after, named.step_name, given_step)
        });

        prop_assert!(given_step.is_some());
        prop_assert_ne!(given_step.as_ref(), Some(&named_step));
        prop_assert_eq!(
            after.run_tokens.get(&named_step),
            before.run_tokens.get(&named_step)
        );
        prop_assert_eq!(after.run_tokens.len(), before.run_tokens.len());
    }

    #[test]
    fn test_release_steps_property_only_the_held_steps_are_released(
        claim_count in 0_usize..3,
    ) {
        let test = TestServer::start();
        let (before, after, mut claimed_steps, runner_id) = block_on(async {
            let started = start_run_at_its_fork(&test).await;
            let runner = &started.runners[0];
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
