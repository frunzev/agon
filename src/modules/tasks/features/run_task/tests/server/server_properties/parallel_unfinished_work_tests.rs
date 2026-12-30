use std::collections::BTreeMap;

use agon_modules::devices::ABANDONED_STEP_TIMEOUT;
use agon_modules::tasks::{
    RepositoryPatch, RunAssignment, RunEvent, StepStatus,
    requeue_abandoned_steps,
};
use agon_modules::workflows::{StepKind, Workflow};
use agon_shared::encryption::DeviceIdentity;
use axum::http::StatusCode;
use chrono::{DateTime, TimeDelta};
use proptest::prelude::*;

use crate::support::server_properties::branching_fixtures::{
    BranchingRun, branching_workflow, claim_step, start_branching_run,
};
use crate::support::server_properties::fixtures::{
    heartbeat_with, send_heartbeat,
};
use crate::support::server_properties::run_fixtures::post_events;
use crate::support::server_properties::test_client::{TestServer, block_on};

const PARALLEL_STEP_NAMES: [&str; 2] = ["left", "right"];
const HOLDER_COUNT: usize = 2;
const RUNNER_COUNT: u8 = 3;
const RESCUER_INDEX: usize = 2;
pub const HOLDER_SLOTS: u32 = 1;
const RESCUER_SLOTS: u32 = 2;
const PATCHED_REPOSITORY: &str = "github.com/acme/app";
const PARALLEL_CASES: u32 = 6;

type SavedWork = BTreeMap<String, Vec<RepositoryPatch>>;

pub struct HeldStep {
    holder_index: usize,
    step_name: String,
}

fn parallel_workflow() -> Workflow {
    let mut steps = Vec::new();
    for step_name in PARALLEL_STEP_NAMES {
        steps.push((step_name, StepKind::Agent));
    }
    branching_workflow(&steps, &[])
}

pub async fn hold_both_steps(
    test: &TestServer,
) -> (BranchingRun, Vec<HeldStep>) {
    let workflow = parallel_workflow();
    let mut started =
        start_branching_run(test, workflow, RUNNER_COUNT, HOLDER_SLOTS).await;
    started.runners.sort_by_key(DeviceIdentity::device_id);
    let mut held_steps = Vec::new();
    let holders = started.runners.iter().take(HOLDER_COUNT);
    for (holder_index, holder) in holders.enumerate() {
        let assignment = claim_step(test, holder).await;
        let assignment = assignment.expect("a parallel step is ready");
        held_steps.push(HeldStep {
            holder_index,
            step_name: assignment.step_name,
        });
    }
    (started, held_steps)
}

fn save_event(step_name: &str, changes: &[RepositoryPatch]) -> RunEvent {
    RunEvent::UnfinishedWorkSaved {
        step_name: step_name.to_owned(),
        changes: changes.to_vec(),
    }
}

fn status_event(step_name: &str, status: StepStatus) -> RunEvent {
    RunEvent::StepStatusChanged {
        step_name: step_name.to_owned(),
        status,
    }
}

async fn post_as_holder(
    test: &TestServer,
    started: &BranchingRun,
    held: &HeldStep,
    events: Vec<RunEvent>,
) -> StatusCode {
    let holder = &started.runners[held.holder_index];
    let (status, _run) = post_events(test, holder, &started.run, events).await;
    status
}

async fn save_work_of_each_step(
    test: &TestServer,
    started: &BranchingRun,
    held_steps: &[HeldStep],
    saved: &SavedWork,
) {
    for held in held_steps {
        let step_name = &held.step_name;
        let events = vec![
            status_event(step_name, StepStatus::Running),
            save_event(step_name, &saved[step_name]),
        ];
        let status = post_as_holder(test, started, held, events).await;
        assert_eq!(status, StatusCode::OK);
    }
}

async fn claim_after_holders_fall_silent(
    test: &TestServer,
    started: &BranchingRun,
) -> Vec<RunAssignment> {
    test.clock
        .advance(ABANDONED_STEP_TIMEOUT + TimeDelta::seconds(1));
    let rescuer = &started.runners[RESCUER_INDEX];
    let heartbeat = heartbeat_with(&[], RESCUER_SLOTS, 0);
    send_heartbeat(test, rescuer, &heartbeat).await;
    requeue_abandoned_steps(&test.server, DateTime::UNIX_EPOCH)
        .expect("the requeue pass works");
    let mut claimed = Vec::new();
    while let Some(assignment) = claim_step(test, rescuer).await {
        claimed.push(assignment);
    }
    claimed
}

fn read_saved_work(test: &TestServer, started: &BranchingRun) -> SavedWork {
    let state = test.server.snapshot_state().expect("the state is readable");
    state.runs[&started.run.id].unfinished_work.clone()
}

fn step_work_strategy(
    step_name: &'static str,
) -> impl Strategy<Value = Vec<RepositoryPatch>> {
    let patches = proptest::collection::vec("[a-z +-]{1,40}", 1..3);
    patches.prop_map(move |patches| {
        let mut changes = Vec::new();
        for (position, patch) in patches.into_iter().enumerate() {
            changes.push(RepositoryPatch {
                address: format!("{PATCHED_REPOSITORY}{position}"),
                patch: format!("{step_name} {patch}"),
                saved_by: None,
            });
        }
        changes
    })
}

fn saved_work_strategy() -> impl Strategy<Value = SavedWork> {
    let [left_name, right_name] = PARALLEL_STEP_NAMES;
    let both = (
        step_work_strategy(left_name),
        step_work_strategy(right_name),
    );
    both.prop_map(move |(left_work, right_work)| {
        BTreeMap::from([
            (left_name.to_owned(), left_work),
            (right_name.to_owned(), right_work),
        ])
    })
}

fn example_saved_work() -> SavedWork {
    let mut saved = SavedWork::new();
    for step_name in PARALLEL_STEP_NAMES {
        let change = RepositoryPatch {
            address: PATCHED_REPOSITORY.to_owned(),
            patch: format!("+ work of {step_name}"),
            saved_by: None,
        };
        saved.insert(step_name.to_owned(), vec![change]);
    }
    saved
}

fn claim_requeued_parallel_steps(saved: &SavedWork) -> Vec<RunAssignment> {
    let test = TestServer::start();
    block_on(async {
        let (started, held_steps) = hold_both_steps(&test).await;
        save_work_of_each_step(&test, &started, &held_steps, saved).await;
        claim_after_holders_fall_silent(&test, &started).await
    })
}

#[test]
fn two_parallel_steps_keep_separate_unfinished_work() {
    let saved = example_saved_work();

    let claimed = claim_requeued_parallel_steps(&saved);

    assert_eq!(claimed.len(), HOLDER_COUNT);
    for assignment in claimed {
        assert_eq!(assignment.unfinished_work, saved[&assignment.step_name]);
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(PARALLEL_CASES))]

    #[test]
    fn test_claim_next_run_property_hands_each_step_only_its_own_work(
        saved in saved_work_strategy(),
    ) {
        let claimed = claim_requeued_parallel_steps(&saved);

        prop_assert_eq!(claimed.len(), HOLDER_COUNT);
        for assignment in claimed {
            let own_work = &saved[&assignment.step_name];
            prop_assert_eq!(&assignment.unfinished_work, own_work);
        }
    }

    #[test]
    fn test_post_run_events_property_finishing_clears_only_its_own_work(
        saved in saved_work_strategy(),
    ) {
        let test = TestServer::start();
        let (kept_work, finished_name, claimed) = block_on(async {
            let (started, held_steps) = hold_both_steps(&test).await;
            save_work_of_each_step(&test, &started, &held_steps, &saved)
                .await;
            let finished = &held_steps[0];
            let finished_name = finished.step_name.clone();
            let finishing = vec![
                save_event(&finished_name, &[]),
                status_event(&finished_name, StepStatus::Done),
            ];
            let status =
                post_as_holder(&test, &started, finished, finishing).await;
            assert_eq!(status, StatusCode::OK);
            let claimed = claim_after_holders_fall_silent(&test, &started)
                .await;
            (read_saved_work(&test, &started), finished_name, claimed)
        });

        let mut expected_work = saved.clone();
        expected_work.remove(&finished_name);
        prop_assert_eq!(kept_work, expected_work);
        prop_assert_eq!(claimed.len(), 1);
        let own_work = &saved[&claimed[0].step_name];
        prop_assert_eq!(&claimed[0].unfinished_work, own_work);
    }

    #[test]
    fn test_post_run_events_property_refuses_saving_another_runners_step(
        saved in saved_work_strategy(),
    ) {
        let test = TestServer::start();
        let (status, kept_work) = block_on(async {
            let (started, held_steps) = hold_both_steps(&test).await;
            let other_name = &held_steps[1].step_name;
            let other_work = &saved[other_name];
            let foreign_save = vec![save_event(other_name, other_work)];
            let status =
                post_as_holder(&test, &started, &held_steps[0], foreign_save)
                    .await;
            (status, read_saved_work(&test, &started))
        });

        prop_assert_eq!(status, StatusCode::FORBIDDEN);
        prop_assert!(kept_work.is_empty());
    }
}
