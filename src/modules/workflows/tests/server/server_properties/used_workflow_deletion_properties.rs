use agon_modules::devices::StoredState;
use agon_modules::tasks::{Run, RunStatus, Task, TaskStart};
use agon_modules::workflows::StepKind;
use agon_shared::encryption::DeviceIdentity;
use agon_shared::ids::TaskId;
use axum::http::StatusCode;
use proptest::prelude::*;
use uuid::Uuid;

use crate::support::server_properties::branching_fixtures::{
    BranchingRun, branching_workflow, claim_and_finish, read_run,
    start_branching_run,
};
use crate::support::server_properties::deletion_fixtures::{
    cancel_run, list_task_ids,
};
use crate::support::server_properties::fixtures::{
    Account, heartbeat_with, save_task, send_heartbeat,
};
use crate::support::server_properties::saved_state::{
    read_state, restart_after_change,
};
use crate::support::server_properties::test_client::{TestServer, block_on};

const USED_WORKFLOW_CASES: u32 = 12;
const STEP_NAMES: [&str; 2] = ["plan", "build"];

async fn finish_steps(
    test: &TestServer,
    runner: &DeviceIdentity,
    step_names: &[&str],
) {
    for step_name in step_names {
        send_heartbeat(test, runner, &heartbeat_with(&[], 1, 0)).await;
        claim_and_finish(test, runner, step_name, None).await;
    }
}

async fn repeat_task_later(test: &TestServer, account: &Account, run: &Run) {
    let started_task = read_state(test).tasks[&run.task_id].clone();
    let task_to_do = Task {
        id: TaskId(Uuid::new_v4()),
        ..started_task
    };
    save_task(test, account, task_to_do, TaskStart::Later).await;
}

fn forget_own_copies(state: &mut StoredState) {
    for record in state.runs.values_mut() {
        record.started_workflow = None;
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(USED_WORKFLOW_CASES))]

    #[test]
    fn test_delete_workflow_property_a_started_task_needs_only_its_copy(
        finished_count in 0..=STEP_NAMES.len(),
        is_cancelled in any::<bool>(),
        has_task_to_do in any::<bool>(),
        keeps_copy in any::<bool>(),
    ) {
        let (finished_steps, open_steps) = STEP_NAMES.split_at(finished_count);
        let can_start_anew = is_cancelled && !open_steps.is_empty();
        let started_test = TestServer::start();
        let (deleted, before, after, ended) = block_on(async {
            let steps = STEP_NAMES.map(|name| (name, StepKind::Agent));
            let workflow = branching_workflow(&steps, &[(0, 1, None, None)]);
            let path = format!("/workflows/{}", workflow.id.0);
            let BranchingRun { account, runners, run } =
                start_branching_run(&started_test, workflow, 1, 1).await;
            finish_steps(&started_test, &runners[0], finished_steps).await;
            if can_start_anew {
                cancel_run(&started_test, &account, &run).await;
            }
            if has_task_to_do {
                repeat_task_later(&started_test, &account, &run).await;
            }
            let test = if keeps_copy {
                started_test
            } else {
                restart_after_change(&started_test, forget_own_copies)
            };

            let before = (
                read_run(&test, &account, &run).await,
                list_task_ids(&test, &account).await,
            );
            let deleted = test.delete(&account.owner, &path).await.status;
            let after = (
                read_run(&test, &account, &run).await,
                list_task_ids(&test, &account).await,
            );
            if !can_start_anew {
                finish_steps(&test, &runners[0], open_steps).await;
            }
            let ended = read_run(&test, &account, &run).await.status;
            (deleted, before, after, ended)
        });

        let is_needed = can_start_anew || has_task_to_do || !keeps_copy;
        let expected = if is_needed {
            StatusCode::CONFLICT
        } else {
            StatusCode::NO_CONTENT
        };
        prop_assert_eq!(deleted, expected);
        prop_assert_eq!(after, before);
        let expected_end = if can_start_anew {
            RunStatus::Cancelled
        } else {
            RunStatus::Done
        };
        prop_assert_eq!(ended, expected_end);
    }
}
