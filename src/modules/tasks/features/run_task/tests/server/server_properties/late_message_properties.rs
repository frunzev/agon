use agon_modules::tasks::{
    ChatAuthor, FollowUp, Run, RunEvent, RunStatus, StepStatus,
    is_run_finished,
};
use agon_modules::workflows::{StepKind, Workflow};
use axum::http::StatusCode;
use proptest::collection::vec;
use proptest::prelude::*;

use crate::support::server_properties::branching_fixtures::{
    answer_step, claim_and_finish, claim_step, read_run, start_branching_run,
};
use crate::support::server_properties::fixtures::{
    heartbeat_with, send_heartbeat,
};
use crate::support::server_properties::follow_up_fixtures::{
    RunEnding, active_step_status_strategy, change_step_status,
    claim_assignment, end_run, run_ending_strategy, send_person_message,
    start_claimed_workspace_run,
};
use crate::support::server_properties::run_fixtures::{
    ClaimedRun, post_events, start_claimed_run,
};
use crate::support::server_properties::test_client::{TestServer, block_on};
use crate::support::server_properties::workflow_fixtures::workflow_with_connections;

const LATE_MESSAGE_CASES: u32 = 8;
const RUNNER_COUNT: u8 = 1;
const RUNNER_SLOTS: u32 = 4;
const PERSON_ANSWER: &str = "looks good";

fn count_unread_messages(run: &Run) -> usize {
    run.chat
        .iter()
        .filter(|message| {
            message.author == ChatAuthor::You && message.read_at.is_none()
        })
        .count()
}

async fn write_messages(
    test: &TestServer,
    claimed: &ClaimedRun,
    message_count: usize,
) {
    let owner = &claimed.account.owner;
    for position in 0..message_count {
        send_person_message(test, owner, &claimed.run, position).await;
    }
}

async fn claim_follow_up(
    test: &TestServer,
    claimed: &ClaimedRun,
) -> Option<FollowUp> {
    let heartbeat = heartbeat_with(&[], RUNNER_SLOTS, 0);
    send_heartbeat(test, &claimed.holder, &heartbeat).await;
    let assignment = claim_assignment(test, &claimed.holder).await?;
    assignment.follow_up
}

async fn work_one_turn(
    test: &TestServer,
    claimed: &ClaimedRun,
    read_count: usize,
    late_count: usize,
) -> Option<FollowUp> {
    change_step_status(test, claimed, StepStatus::Running).await;
    let reading = vec![RunEvent::MessagesRead {
        count: read_count,
        step_name: Some(claimed.run.steps[0].name.clone()),
    }];
    let (status, _run) =
        post_events(test, &claimed.holder, &claimed.run, reading).await;
    assert_eq!(status, StatusCode::OK);
    write_messages(test, claimed, late_count).await;
    change_step_status(test, claimed, StepStatus::Done).await;
    claim_follow_up(test, claimed).await
}

pub fn name_step(position: usize) -> String {
    format!("step-{position}")
}

pub fn workflow_ended_by_a_person(agent_count: usize) -> Workflow {
    let mut connections = Vec::new();
    for position in 0..agent_count {
        connections.push((position, position + 1));
    }
    let mut workflow =
        workflow_with_connections(agent_count + 1, &connections);
    workflow.agents[agent_count].step_kind = StepKind::Person;
    workflow
}

async fn write_around_the_answer(
    agent_count: usize,
    early_count: usize,
    late_count: usize,
) -> (Run, Option<String>) {
    let test = TestServer::start();
    let workflow = workflow_ended_by_a_person(agent_count);
    let started =
        start_branching_run(&test, workflow, RUNNER_COUNT, RUNNER_SLOTS).await;
    let run = &started.run;
    let runner = &started.runners[0];
    let owner = &started.account.owner;
    for position in 0..agent_count {
        claim_and_finish(&test, runner, &name_step(position), None).await;
    }

    for position in 0..early_count {
        send_person_message(&test, owner, run, position).await;
    }
    let person_step = name_step(agent_count);
    let answered =
        answer_step(&test, owner, run, &person_step, PERSON_ANSWER).await;
    assert_eq!(answered.status, StatusCode::OK, "{answered:?}");
    for position in 0..late_count {
        send_person_message(&test, owner, run, position).await;
    }

    let answered_run = read_run(&test, &started.account, run).await;
    let assignment = claim_step(&test, runner).await;
    let next_step = assignment.map(|assignment| assignment.step_name);
    (answered_run, next_step)
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(LATE_MESSAGE_CASES))]

    #[test]
    fn test_go_on_with_unread_messages_property_each_one_is_told_once(
        late_counts in vec(1_usize..3, 1..4),
    ) {
        let test = TestServer::start();
        let (follow_ups, last_follow_up, last_run) = block_on(async {
            let claimed = start_claimed_run(&test).await;
            let mut read_count = 0;
            let mut follow_ups = Vec::new();
            for late_count in &late_counts {
                let follow_up =
                    work_one_turn(&test, &claimed, read_count, *late_count)
                        .await;
                follow_ups.push(follow_up);
                read_count += late_count;
            }
            let last_follow_up =
                work_one_turn(&test, &claimed, read_count, 0).await;
            let last_run =
                read_run(&test, &claimed.account, &claimed.run).await;
            (follow_ups, last_follow_up, last_run)
        });

        let mut read_count = 0;
        for (follow_up, late_count) in follow_ups.iter().zip(&late_counts) {
            let expected_follow_up = FollowUp {
                answered_user_messages: read_count,
            };
            prop_assert_eq!(*follow_up, Some(expected_follow_up));
            read_count += late_count;
        }
        prop_assert_eq!(last_follow_up, None);
        prop_assert_eq!(last_run.status, RunStatus::Done);
        prop_assert_eq!(count_unread_messages(&last_run), 0);
    }

    #[test]
    fn test_go_on_with_unread_messages_property_a_silent_agent_goes_on_once(
        late_count in 1_usize..4,
    ) {
        let test = TestServer::start();
        let (first, second, last_run) = block_on(async {
            let claimed = start_claimed_run(&test).await;
            let first = work_one_turn(&test, &claimed, 0, late_count).await;
            let second = work_one_turn(&test, &claimed, 0, 0).await;
            let last_run =
                read_run(&test, &claimed.account, &claimed.run).await;
            (first, second, last_run)
        });

        prop_assert!(first.is_some());
        prop_assert_eq!(second, None);
        prop_assert_eq!(last_run.status, RunStatus::Done);
        prop_assert_eq!(count_unread_messages(&last_run), late_count);
    }

    #[test]
    fn test_go_on_with_unread_messages_property_only_after_a_good_end(
        active_status in active_step_status_strategy(),
        ending in run_ending_strategy(),
        late_count in 1_usize..3,
    ) {
        let test = TestServer::start();
        let (ended_run, follow_up) = block_on(async {
            let claimed = start_claimed_workspace_run(&test).await;
            change_step_status(&test, &claimed, StepStatus::Running).await;
            change_step_status(&test, &claimed, active_status).await;
            write_messages(&test, &claimed, late_count).await;
            end_run(&test, &claimed, ending).await;
            let ended_run =
                read_run(&test, &claimed.account, &claimed.run).await;
            (ended_run, claim_follow_up(&test, &claimed).await)
        });

        let is_good_end = matches!(ending, RunEnding::Done);
        prop_assert_eq!(follow_up.is_some(), is_good_end);
        prop_assert_eq!(!is_run_finished(ended_run.status), is_good_end);
        prop_assert_eq!(count_unread_messages(&ended_run), late_count);
    }

    #[test]
    fn test_record_person_answer_property_the_last_agent_hears_messages(
        agent_count in 1_usize..3,
        early_count in 0_usize..2,
        late_count in 0_usize..2,
    ) {
        let writing =
            write_around_the_answer(agent_count, early_count, late_count);
        let (answered_run, next_step) = block_on(writing);

        let is_written_to = early_count + late_count > 0;
        let last_agent_step = name_step(agent_count - 1);
        prop_assert_eq!(!is_run_finished(answered_run.status), is_written_to);
        prop_assert_eq!(next_step, is_written_to.then_some(last_agent_step));
    }

    #[test]
    fn test_find_last_agent_step_property_a_person_is_never_put_to_work(
        early_count in 1_usize..3,
        late_count in 0_usize..2,
    ) {
        let writing = write_around_the_answer(0, early_count, late_count);
        let (answered_run, next_step) = block_on(writing);

        prop_assert_eq!(answered_run.status, RunStatus::Done);
        prop_assert_eq!(next_step, None);
    }
}
