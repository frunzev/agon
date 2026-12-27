use axum::http::StatusCode;
use orchestration_api::work::RunEvent;
use orchestration_core::run::{Run, RunFailure, RunStatus, StepStatus};
use orchestration_core::workflow::Workflow;
use proptest::prelude::*;

use crate::branching_fixtures::{
    BranchingRun, claim_and_finish, claim_step, read_run, start_branching_run,
};
use crate::fixtures::SEALED_DETAILS;
use crate::follow_up_fixtures::send_person_message;
use crate::run_fixtures::post_events;
use crate::run_requests::retry_run;
use crate::test_client::{TestServer, block_on};
use crate::workflow_fixtures::workflow_with_connections;

const RETRY_CASES: u32 = 6;
const RUNNER_SLOTS: u32 = 16;
const MOST_STEPS: usize = 5;

fn chain_workflow(step_count: usize) -> Workflow {
    let mut connections = Vec::new();
    for position in 1..step_count {
        connections.push((position - 1, position));
    }
    workflow_with_connections(step_count, &connections)
}

async fn fail_next_step(test: &TestServer, started: &BranchingRun) -> Run {
    let runner = &started.runners[0];
    let assignment = claim_step(test, runner).await.expect("a ready step");
    let failure = RunFailure {
        step_name: assignment.step_name,
        runner: Some(runner.device_id()),
        reason: SEALED_DETAILS.to_owned(),
        retry_runs_on_same_runner: false,
    };
    let events = vec![RunEvent::Failed { failure }];
    let (status, failed) =
        post_events(test, runner, &started.run, events).await;
    assert_eq!(status, StatusCode::OK);
    failed.expect("the failed run is returned")
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(RETRY_CASES))]

    #[test]
    fn test_retry_run_property_finished_workflow_steps_are_kept(
        (step_count, done_count) in (2..=MOST_STEPS).prop_flat_map(
            |step_count| (Just(step_count), 1..step_count),
        ),
    ) {
        let test = TestServer::start();
        let (failed, retried, next_step) = block_on(async {
            let workflow = chain_workflow(step_count);
            let started =
                start_branching_run(&test, workflow, 1, RUNNER_SLOTS).await;
            let runner = &started.runners[0];
            for position in 0..done_count {
                let step_name = format!("step-{position}");
                claim_and_finish(&test, runner, &step_name, None).await;
            }
            let failed = fail_next_step(&test, &started).await;
            let response =
                retry_run(&test, &started.account, &started.run).await;
            assert_eq!(response.status, StatusCode::OK, "{response:?}");
            let retried =
                read_run(&test, &started.account, &started.run).await;
            let next = claim_step(&test, runner).await;
            (failed, retried, next.map(|assignment| assignment.step_name))
        });

        prop_assert_eq!(failed.status, RunStatus::Failed);
        prop_assert_eq!(
            &retried.steps[..done_count],
            &failed.steps[..done_count]
        );
        for step in &retried.steps[done_count..] {
            prop_assert_eq!(step.status, StepStatus::Waiting);
            prop_assert_eq!(&step.runner, &None);
        }
        prop_assert_eq!(next_step, Some(format!("step-{done_count}")));
    }

    #[test]
    fn test_queue_follow_up_property_only_the_last_step_works_again(
        step_count in 2..=MOST_STEPS,
    ) {
        let test = TestServer::start();
        let (finished, reopened) = block_on(async {
            let workflow = chain_workflow(step_count);
            let started =
                start_branching_run(&test, workflow, 1, RUNNER_SLOTS).await;
            let runner = &started.runners[0];
            for position in 0..step_count {
                let step_name = format!("step-{position}");
                claim_and_finish(&test, runner, &step_name, None).await;
            }
            let account = &started.account;
            let finished = read_run(&test, account, &started.run).await;
            let reopened =
                send_person_message(&test, &account.owner, &finished, 0)
                    .await;
            (finished, reopened)
        });

        let last = step_count - 1;
        prop_assert_eq!(finished.status, RunStatus::Done);
        prop_assert_eq!(&reopened.steps[..last], &finished.steps[..last]);
        prop_assert_eq!(reopened.steps[last].status, StepStatus::Waiting);
    }
}
