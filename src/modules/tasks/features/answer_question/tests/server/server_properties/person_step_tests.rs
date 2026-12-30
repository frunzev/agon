use agon_modules::tasks::{OpenPersonStep, RunStatus, StepStatus};
use agon_modules::workflows::{StepKind, Workflow};
use agon_shared::wire::ApiErrorBody;
use axum::http::StatusCode;
use proptest::prelude::*;

use crate::server::server_properties::review_loop_workflow::review_loop_workflow;
use crate::support::server_properties::branching_fixtures::{
    BranchingRun, answer_step, claim_and_finish, claim_step, find_step,
    read_run, start_branching_run,
};
use crate::support::server_properties::fixtures::SEALED_DETAILS;
use crate::support::server_properties::test_client::{TestServer, block_on};

const RUNNER_SLOTS: u32 = 2;
pub const PERSON_STEPS_PATH: &str = "/person-steps";

const APPROVE_STEP: (&str, StepKind) = ("approve", StepKind::Person);
const APPROVAL_ROUND_LIMIT: u32 = 1;

fn approval_workflow() -> Workflow {
    review_loop_workflow(APPROVE_STEP, APPROVAL_ROUND_LIMIT)
}

pub async fn reach_the_question(test: &TestServer) -> BranchingRun {
    let started =
        start_branching_run(test, approval_workflow(), 1, RUNNER_SLOTS).await;
    claim_and_finish(test, &started.runners[0], "draft", None).await;
    started
}

pub async fn list_open_steps(
    test: &TestServer,
    started: &BranchingRun,
) -> Vec<OpenPersonStep> {
    let response = test.get(&started.account.owner, PERSON_STEPS_PATH).await;
    assert_eq!(response.status, StatusCode::OK, "{response:?}");
    response.json()
}

#[test]
fn a_person_step_waits_and_is_never_claimed() {
    let test = TestServer::start();

    let (run, leftover, open_steps) = block_on(async {
        let started = reach_the_question(&test).await;
        let leftover = claim_step(&test, &started.runners[0]).await;
        let open_steps = list_open_steps(&test, &started).await;
        let run = read_run(&test, &started.account, &started.run).await;
        (run, leftover, open_steps)
    });

    assert!(leftover.is_none());
    assert_eq!(
        find_step(&run, "approve").status,
        StepStatus::WaitingForPerson
    );
    assert_eq!(run.status, RunStatus::Running);
    let [open_step] = open_steps.as_slice() else {
        panic!("one person step is open: {open_steps:?}");
    };
    assert_eq!(open_step.run_id, run.id);
    assert_eq!(open_step.step_name, "approve");
    assert_eq!(open_step.question, SEALED_DETAILS);
    assert_eq!(open_step.choices, vec!["approved", "changes"]);
    assert!(open_step.asked_at.is_some());
}

#[test]
fn a_runner_cannot_answer_a_person_step() {
    let test = TestServer::start();

    let status = block_on(async {
        let started = reach_the_question(&test).await;
        let runner = &started.runners[0];
        answer_step(&test, runner, &started.run, "approve", "approved")
            .await
            .status
    });

    assert_eq!(status, StatusCode::FORBIDDEN);
}

#[test]
fn an_answer_to_a_step_that_is_not_waiting_is_refused() {
    let test = TestServer::start();

    let status = block_on(async {
        let started =
            start_branching_run(&test, approval_workflow(), 1, RUNNER_SLOTS)
                .await;
        let owner = &started.account.owner;
        answer_step(&test, owner, &started.run, "approve", "approved")
            .await
            .status
    });

    assert_eq!(status, StatusCode::CONFLICT);
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(6))]

    #[test]
    fn test_answer_person_step_property_refuses_answers_with_the_choices(
        answer in "[x-z]{1,8}",
    ) {
        let test = TestServer::start();

        let (response, run) = block_on(async {
            let started = reach_the_question(&test).await;
            let owner = &started.account.owner;
            let response =
                answer_step(&test, owner, &started.run, "approve", &answer)
                    .await;
            let run = read_run(&test, &started.account, &started.run).await;
            (response, run)
        });

        prop_assert_eq!(response.status, StatusCode::BAD_REQUEST);
        let error_body: ApiErrorBody = response.json();
        prop_assert_eq!(error_body.choices, vec!["approved", "changes"]);
        prop_assert_eq!(
            find_step(&run, "approve").status,
            StepStatus::WaitingForPerson
        );
    }
}
