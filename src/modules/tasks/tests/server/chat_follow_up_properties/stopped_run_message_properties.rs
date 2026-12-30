use std::ops::Range;

use agon_modules::tasks::{
    FollowUp, Run, RunAssignment, RunEvent, RunStatus, StepStatus,
    is_run_finished,
};
use agon_modules::workflows::{StepKind, Workflow};
use axum::http::StatusCode;
use proptest::prelude::*;

use crate::run_task::server::server_properties::late_message_properties::{
    name_step, workflow_ended_by_a_person,
};
use crate::server::server_properties::review_loop_workflow::review_loop_workflow;
use crate::support::server_properties::branching_fixtures::{
    BranchingRun, answer_step, claim_and_finish, claim_step, find_step,
    finish_claimed_step, read_run, start_branching_run,
};
use crate::support::server_properties::follow_up_fixtures::{
    chat_texts, numbered_text, send_person_message,
};
use crate::support::server_properties::run_fixtures::post_events;
use crate::support::server_properties::run_requests::cancel_run;
use crate::support::server_properties::test_client::{TestServer, block_on};
use crate::support::server_properties::workflow_fixtures::chain_workflow;

const STOPPED_RUN_CASES: u32 = 8;
const RUNNER_COUNT: u8 = 1;
const RUNNER_SLOTS: u32 = 16;
const MOST_STEPS: usize = 3;
const MOST_MESSAGES: usize = 3;
const PERSON_ANSWER: &str = "looks good";
const DRAFT_STEP: &str = "draft";
const REVIEW_STEP: &str = "review";
const CHANGES_OUTCOME: Option<&str> = Some("changes");

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum StopMoment {
    BeforeTheClaim,
    BeforeTheAgent,
    AtWork,
}

fn stop_moment_strategy() -> impl Strategy<Value = StopMoment> {
    prop_oneof![
        Just(StopMoment::BeforeTheClaim),
        Just(StopMoment::BeforeTheAgent),
        Just(StopMoment::AtWork),
    ]
}

fn expected_texts(message_count: usize) -> Vec<String> {
    (0..message_count).map(numbered_text).collect()
}

async fn start_workflow(
    test: &TestServer,
    workflow: Workflow,
) -> BranchingRun {
    start_branching_run(test, workflow, RUNNER_COUNT, RUNNER_SLOTS).await
}

async fn finish_steps(
    test: &TestServer,
    started: &BranchingRun,
    positions: Range<usize>,
) {
    for position in positions {
        let step_name = name_step(position);
        claim_and_finish(test, &started.runners[0], &step_name, None).await;
    }
}

async fn report(test: &TestServer, started: &BranchingRun, event: RunEvent) {
    let runner = &started.runners[0];
    let (status, _run) =
        post_events(test, runner, &started.run, vec![event]).await;
    assert_eq!(status, StatusCode::OK);
}

async fn begin_step(
    test: &TestServer,
    started: &BranchingRun,
) -> RunAssignment {
    let assignment = claim_step(test, &started.runners[0]).await;
    let assignment = assignment.expect("a step is ready");
    let running = RunEvent::StepStatusChanged {
        step_name: assignment.step_name.clone(),
        status: StepStatus::Running,
    };
    report(test, started, running).await;
    assignment
}

async fn stop(test: &TestServer, started: &BranchingRun) {
    let stopped = cancel_run(test, &started.account, &started.run).await;
    assert_eq!(stopped.status, StatusCode::OK, "{stopped:?}");
}

async fn stop_at(
    test: &TestServer,
    started: &BranchingRun,
    moment: StopMoment,
) {
    match moment {
        StopMoment::BeforeTheClaim => {}
        StopMoment::BeforeTheAgent => {
            let claimed = claim_step(test, &started.runners[0]).await;
            assert!(claimed.is_some(), "a step is ready");
        }
        StopMoment::AtWork => {
            begin_step(test, started).await;
        }
    }
    stop(test, started).await;
}

async fn write_messages(
    test: &TestServer,
    started: &BranchingRun,
    message_count: usize,
) -> Run {
    let owner = &started.account.owner;
    for position in 0..message_count {
        send_person_message(test, owner, &started.run, position).await;
    }
    read_run(test, &started.account, &started.run).await
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(STOPPED_RUN_CASES))]

    #[test]
    fn test_wake_run_property_a_message_starts_all_that_was_stopped(
        (step_count, done_count) in (1..=MOST_STEPS).prop_flat_map(
            |step_count| (Just(step_count), 0..step_count),
        ),
        moment in stop_moment_strategy(),
        message_count in 1..=MOST_MESSAGES,
    ) {
        let test = TestServer::start();
        let (woken, assignment, ended) = block_on(async {
            let started =
                start_workflow(&test, chain_workflow(step_count)).await;
            finish_steps(&test, &started, 0..done_count).await;
            stop_at(&test, &started, moment).await;

            let woken = write_messages(&test, &started, message_count).await;
            let assignment = begin_step(&test, &started).await;
            let reading = RunEvent::MessagesRead {
                count: message_count,
                step_name: None,
            };
            report(&test, &started, reading).await;
            let runner = &started.runners[0];
            finish_claimed_step(&test, runner, &assignment, None).await;
            finish_steps(&test, &started, done_count + 1..step_count).await;
            let ended = read_run(&test, &started.account, &started.run).await;
            (woken, assignment, ended)
        });

        prop_assert!(!is_run_finished(woken.status), "{:?}", woken);
        prop_assert_eq!(chat_texts(&woken), expected_texts(message_count));
        prop_assert_eq!(assignment.step_name, name_step(done_count));
        let keeps_its_session = moment == StopMoment::AtWork;
        prop_assert_eq!(assignment.follow_up.is_some(), keeps_its_session);
        prop_assert_eq!(ended.status, RunStatus::Done);
        for step in &ended.steps {
            prop_assert_eq!(step.status, StepStatus::Done);
        }
    }

    #[test]
    fn test_wake_run_property_a_message_nobody_took_is_told_with_the_next(
        step_count in 1..=MOST_STEPS,
        stop_count in 1..=MOST_MESSAGES,
    ) {
        let test = TestServer::start();
        let assignment = block_on(async {
            let started =
                start_workflow(&test, chain_workflow(step_count)).await;
            finish_steps(&test, &started, 0..step_count).await;

            let owner = &started.account.owner;
            let run = &started.run;
            for position in 0..stop_count {
                send_person_message(&test, owner, run, position).await;
                stop(&test, &started).await;
            }
            send_person_message(&test, owner, run, stop_count).await;
            begin_step(&test, &started).await
        });

        prop_assert_eq!(assignment.step_name, name_step(step_count - 1));
        let nothing_answered = FollowUp { answered_user_messages: 0 };
        prop_assert_eq!(assignment.follow_up, Some(nothing_answered));
        let told_texts = chat_texts(&assignment.run);
        prop_assert_eq!(told_texts, expected_texts(stop_count + 1));
    }

    #[test]
    fn test_wake_run_property_a_stopped_question_is_asked_again(
        agent_count in 0..MOST_STEPS,
        message_count in 1..=MOST_MESSAGES,
    ) {
        let test = TestServer::start();
        let person_step = name_step(agent_count);
        let (woken, answered, next_step) = block_on(async {
            let workflow = workflow_ended_by_a_person(agent_count);
            let started = start_workflow(&test, workflow).await;
            finish_steps(&test, &started, 0..agent_count).await;
            stop(&test, &started).await;
            let woken = write_messages(&test, &started, message_count).await;

            let owner = &started.account.owner;
            let run = &started.run;
            let answered =
                answer_step(&test, owner, run, &person_step, PERSON_ANSWER)
                    .await;
            let claimed = claim_step(&test, &started.runners[0]).await;
            (woken, answered, claimed.map(|assignment| assignment.step_name))
        });

        let asked_step = find_step(&woken, &person_step);
        prop_assert_eq!(asked_step.status, StepStatus::WaitingForPerson);
        prop_assert_eq!(answered.status, StatusCode::OK);
        prop_assert_eq!(next_step, agent_count.checked_sub(1).map(name_step));
    }

    #[test]
    fn test_forget_conversations_of_earlier_rounds_property_rounds_are_new(
        round_count in 1_u32..4,
    ) {
        let test = TestServer::start();
        let (woken, later_follow_ups) = block_on(async {
            let review_step = (REVIEW_STEP, StepKind::Agent);
            let workflow = review_loop_workflow(review_step, round_count);
            let started = start_workflow(&test, workflow).await;
            let runner = &started.runners[0];
            claim_and_finish(&test, runner, DRAFT_STEP, None).await;
            begin_step(&test, &started).await;
            stop(&test, &started).await;
            write_messages(&test, &started, 1).await;
            let woken =
                claim_and_finish(&test, runner, REVIEW_STEP, CHANGES_OUTCOME)
                    .await;

            let round = [(DRAFT_STEP, None), (REVIEW_STEP, CHANGES_OUTCOME)];
            let mut later_follow_ups = Vec::new();
            for _round in 0..round_count {
                for (step_name, outcome) in round {
                    let assignment =
                        claim_and_finish(&test, runner, step_name, outcome)
                            .await;
                    later_follow_ups.push(assignment.follow_up);
                }
            }
            (woken, later_follow_ups)
        });

        prop_assert!(woken.follow_up.is_some());
        prop_assert!(later_follow_ups.iter().all(Option::is_none));
    }
}
