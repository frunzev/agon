use agon_modules::devices::StoredState;
use agon_modules::tasks::RunnerTarget;
use agon_modules::workflows::{
    Workflow, render_workflow_document, sign_document,
};
use agon_shared::encryption::DeviceIdentity;
use agon_shared::ids::WorkflowId;
use axum::http::StatusCode;
use proptest::prelude::*;

use crate::support::server_properties::claim_fixtures::{
    claim, pair_runners, queue_runs,
};
use crate::support::server_properties::fixtures::{
    create_account, create_project, heartbeat_with, send_heartbeat,
};
use crate::support::server_properties::local_folder_tests::folders_on_two_devices;
use crate::support::server_properties::saved_state::restart_after_change;
use crate::support::server_properties::signature_check_fixtures::plan_workflow_task;
use crate::support::server_properties::test_client::{TestServer, block_on};
use crate::support::server_properties::workflow_fixtures::{
    create_signed_workflow, workflow_with_connections,
};

const RECORD_CASES: u32 = 6;
const RUNNER_SLOTS: u32 = 4;
const RUNNER_COUNT: u8 = 2;
const MOST_RUNS: usize = 3;
const FEWEST_STEPS: usize = 2;
const MOST_STEPS: usize = 5;

fn repeat_first_step_name(
    state: &mut StoredState,
    workflow_id: WorkflowId,
    signer: &DeviceIdentity,
) {
    let record = state
        .workflows
        .get_mut(&workflow_id)
        .expect("a stored workflow");
    let mut repeated = record.current.clone();
    let last_index = repeated.agents.len() - 1;
    let first_name = repeated.agents[0].name.clone();
    repeated.agents[last_index].name = first_name;
    let document = render_workflow_document(&repeated);
    let resigned_workflow = Workflow {
        signature: Some(sign_document(signer, &document)),
        ..repeated
    };
    record.current = resigned_workflow.clone();
    record.last_signed = Some(resigned_workflow);
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(RECORD_CASES))]

    #[test]
    fn test_start_run_property_a_signed_but_broken_workflow_never_starts(
        step_count in FEWEST_STEPS..=MOST_STEPS,
    ) {
        let test = TestServer::start();
        let (account, workflow_id, runs_path) = block_on(async {
            let account = create_account(&test).await;
            let workflow = workflow_with_connections(step_count, &[]);
            let signed =
                create_signed_workflow(&test, &account, workflow).await;
            let runs_path =
                plan_workflow_task(&test, &account, signed.id).await;
            (account, signed.id, runs_path)
        });
        let restarted = restart_after_change(&test, |state| {
            repeat_first_step_name(state, workflow_id, &account.owner);
        });

        let response =
            block_on(restarted.post_empty(&account.owner, &runs_path));

        prop_assert_eq!(response.status, StatusCode::UNPROCESSABLE_ENTITY);
        prop_assert!(restarted.server.snapshot_state()?.runs.is_empty());
    }

    #[test]
    fn test_claim_next_run_property_folders_on_two_devices_reach_no_runner(
        folders in folders_on_two_devices(),
        run_count in 1..=MOST_RUNS,
    ) {
        let test = TestServer::start();
        let (runners, project_id) = block_on(async {
            let account = create_account(&test).await;
            let runners =
                pair_runners(&test, &account, RUNNER_COUNT, RUNNER_SLOTS)
                    .await;
            let project = create_project(&test, &account).await;
            let target = RunnerTarget::AnyFreeRunner;
            queue_runs(&test, &account, project.id, &target, run_count).await;
            (runners, project.id)
        });
        let restarted = restart_after_change(&test, |state| {
            let project =
                state.projects.get_mut(&project_id).expect("a project");
            project.repositories = folders.to_vec();
        });

        let heartbeat = heartbeat_with(&[], RUNNER_SLOTS, 0);
        for runner in &runners {
            block_on(send_heartbeat(&restarted, runner, &heartbeat));
        }
        for runner in &runners {
            let claimed = block_on(claim(&restarted, runner));
            prop_assert_eq!(claimed.assignment, None);
        }
    }
}
