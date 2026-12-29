use axum::http::StatusCode;
use orchestration_api::work::{
    RunEvent, SendChatMessageRequest, StepInWork, TaskStart,
};
use orchestration_core::agent_choice::AgentChoice;
use orchestration_core::agent_kind_label::label_agent_kind;
use orchestration_core::agent_place::AgentPlace;
use orchestration_core::agent_subscription::ExtraSubscriptionNumber;
use orchestration_core::run::{ChatAuthor, ChatMessage, Run, RunStatus};
use orchestration_core::runner_agents::{AgentLoginState, RunnerAgent};
use orchestration_core::task::{Task, TaskDoer};
use orchestration_core::workflow::AgentKind;
use proptest::prelude::*;
use proptest::sample::select;

use crate::agent_choice_tests::choosing_message;
use crate::claim_fixtures::claim_beside;
use crate::fixtures::{heartbeat_with, save_task, send_heartbeat};
use crate::follow_up_fixtures::{
    RunEnding, agent_message, chat_texts, end_run, person_message,
    run_ending_strategy, send_person_message, start_claimed_workspace_run,
};
use crate::run_fixtures::{
    ClaimedRun, numbered_log_events, post_events, run_path, start_claimed_run,
};
use crate::run_requests::read_saved_task;
use crate::test_client::{TestResponse, TestServer, block_on};

const CASES: u32 = 8;
const MOST_LINES: usize = 4;
const RUNNER_SLOTS: u32 = 2;
const OLD_SESSION: &str = "session-of-the-old-agent";
const SECOND_SUBSCRIPTION: u32 = 2;

fn other_agent_strategy() -> impl Strategy<Value = AgentKind> {
    select(vec![AgentKind::Codex, AgentKind::GeminiCli])
}

fn stage_strategy() -> impl Strategy<Value = Option<RunEnding>> {
    proptest::option::of(run_ending_strategy())
}

async fn send_choice(
    test: &TestServer,
    claimed: &ClaimedRun,
    choice: AgentChoice,
) -> TestResponse {
    let request = SendChatMessageRequest {
        message: choosing_message(test, choice),
    };
    let messages_path = format!("{}/messages", run_path(&claimed.run));
    let owner = &claimed.account.owner;
    test.post(owner, &messages_path, &request).await
}

async fn read_task(test: &TestServer, claimed: &ClaimedRun) -> Task {
    read_saved_task(test, &claimed.account, claimed.run.task_id).await
}

async fn work_for_a_while(
    test: &TestServer,
    claimed: &ClaimedRun,
    line_count: usize,
) {
    send_person_message(test, &claimed.account.owner, &claimed.run, 1).await;
    let step_name = claimed.run.steps[0].name.clone();
    let mut events = numbered_log_events(test.now(), &step_name, line_count);
    events.push(RunEvent::SessionStarted {
        session: OLD_SESSION.to_owned(),
        step_name: Some(step_name.clone()),
    });
    events.push(RunEvent::MessagesRead {
        count: 1,
        step_name: Some(step_name),
    });
    events.push(RunEvent::ChatAppended {
        message: agent_message(test, 2),
    });
    let (status, _run) =
        post_events(test, &claimed.holder, &claimed.run, events).await;
    assert_eq!(status, StatusCode::OK);
}

fn check_new_agent_starts_afresh(
    run: &Run,
    agent: AgentKind,
    line_count: usize,
) -> Result<(), TestCaseError> {
    let agent_name = label_agent_kind(agent);
    prop_assert_eq!(run.status, RunStatus::Queued);
    prop_assert_eq!(run.steps.len(), 1);
    prop_assert_eq!(run.steps[0].name.as_str(), agent_name);
    prop_assert_eq!(&run.steps[0].runner, &None);
    prop_assert_eq!(&run.agent_session, &None);
    prop_assert_eq!(run.log.len(), line_count);
    for line in &run.log {
        prop_assert_eq!(line.step_name.as_str(), agent_name);
    }
    prop_assert_eq!(chat_texts(run).len(), 3);
    Ok(())
}

fn old_step_in_work(claimed: &ClaimedRun) -> StepInWork {
    StepInWork {
        run_id: claimed.run.id,
        step_name: claimed.run.steps[0].name.clone(),
    }
}

async fn check_handover(
    agent: AgentKind,
    stage: Option<RunEnding>,
    line_count: usize,
) -> Result<(), TestCaseError> {
    let test = TestServer::start();
    let claimed = start_claimed_run(&test).await;
    work_for_a_while(&test, &claimed, line_count).await;
    if let Some(ending) = stage {
        end_run(&test, &claimed, ending).await;
    }
    let choice = AgentChoice::plain(agent);

    let response = send_choice(&test, &claimed, choice.clone()).await;

    prop_assert_eq!(response.status, StatusCode::OK);
    check_new_agent_starts_afresh(&response.json(), agent, line_count)?;
    let task = read_task(&test, &claimed).await;
    prop_assert_eq!(task.doer, TaskDoer::OneAgent(choice));

    let old_step = [old_step_in_work(&claimed)];
    let while_stopping = claim_beside(&test, &claimed.holder, &old_step).await;
    let elsewhere = claim_beside(&test, &claimed.other, &[]).await;
    prop_assert!(while_stopping.assignment.is_none());
    prop_assert!(elsewhere.assignment.is_none());

    let taken = claim_beside(&test, &claimed.holder, &[]).await;
    let assignment = taken.assignment.expect("the same runner goes on");
    prop_assert_eq!(assignment.run.id, claimed.run.id);
    prop_assert_eq!(&assignment.run.agent_session, &None);
    prop_assert!(assignment.follow_up.is_none());
    prop_assert_eq!(chat_texts(&assignment.run).len(), 3);
    Ok(())
}

async fn send_late_message(
    test: &TestServer,
    claimed: &ClaimedRun,
    author: ChatAuthor,
    agent: AgentKind,
) -> StatusCode {
    let message = ChatMessage {
        author,
        choice: Some(AgentChoice::plain(agent)),
        ..person_message(test, 0)
    };
    let events = vec![RunEvent::ChatAppended { message }];
    let (status, _run) =
        post_events(test, &claimed.holder, &claimed.run, events).await;
    status
}

async fn report_second_subscription(
    test: &TestServer,
    claimed: &ClaimedRun,
    state: AgentLoginState,
) -> AgentChoice {
    let subscription =
        ExtraSubscriptionNumber::try_from(SECOND_SUBSCRIPTION).ok();
    let mut heartbeat = heartbeat_with(&[], RUNNER_SLOTS, 1);
    heartbeat.agents = vec![RunnerAgent {
        agent: AgentKind::Codex,
        subscription,
        place: AgentPlace::LocalProcess,
        state,
    }];
    send_heartbeat(test, &claimed.holder, &heartbeat).await;
    AgentChoice {
        subscription,
        ..AgentChoice::plain(AgentKind::Codex)
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(CASES))]

    #[test]
    fn test_hand_run_over_property_the_new_agent_goes_on_at_any_stage(
        agent in other_agent_strategy(),
        stage in stage_strategy(),
        line_count in 0..MOST_LINES,
    ) {
        block_on(check_handover(agent, stage, line_count))?;
    }

    #[test]
    fn test_find_new_agent_property_only_the_person_changes_the_agent(
        agent in other_agent_strategy(),
        author in select(vec![ChatAuthor::Agent, ChatAuthor::Tool]),
    ) {
        block_on(async {
            let test = TestServer::start();
            let claimed = start_claimed_run(&test).await;
            let before = read_task(&test, &claimed).await;

            let status =
                send_late_message(&test, &claimed, author, agent).await;

            let after = read_task(&test, &claimed).await;
            prop_assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
            prop_assert_eq!(after, before);
            Ok(())
        })?;
    }

    #[test]
    fn test_check_handover_property_a_workspace_chat_keeps_its_agent(
        agent in other_agent_strategy(),
    ) {
        block_on(async {
            let test = TestServer::start();
            let claimed = start_claimed_workspace_run(&test).await;
            let before = read_task(&test, &claimed).await;

            let choice = AgentChoice::plain(agent);
            let response = send_choice(&test, &claimed, choice).await;

            let after = read_task(&test, &claimed).await;
            prop_assert_eq!(
                response.status,
                StatusCode::UNPROCESSABLE_ENTITY
            );
            prop_assert_eq!(after, before);
            Ok(())
        })?;
    }

    #[test]
    fn test_check_handover_property_an_extra_login_must_be_on_the_computer(
        state in select(vec![
            AgentLoginState::LoggedIn,
            AgentLoginState::NotLoggedIn,
            AgentLoginState::Unknown,
        ]),
    ) {
        block_on(async {
            let test = TestServer::start();
            let claimed = start_claimed_run(&test).await;
            let choice =
                report_second_subscription(&test, &claimed, state).await;

            let response = send_choice(&test, &claimed, choice).await;

            let is_logged_in = state == AgentLoginState::LoggedIn;
            prop_assert_eq!(response.status.is_success(), is_logged_in);
            Ok(())
        })?;
    }

    #[test]
    fn test_send_person_message_property_an_older_run_changes_no_agent(
        agent in other_agent_strategy(),
        ending in run_ending_strategy(),
    ) {
        block_on(async {
            let test = TestServer::start();
            let claimed = start_claimed_run(&test).await;
            end_run(&test, &claimed, ending).await;
            let task = read_task(&test, &claimed).await;
            save_task(&test, &claimed.account, task, TaskStart::Now).await;
            let before = read_task(&test, &claimed).await;

            let choice = AgentChoice::plain(agent);
            let response = send_choice(&test, &claimed, choice).await;

            let after = read_task(&test, &claimed).await;
            prop_assert_eq!(response.status, StatusCode::CONFLICT);
            prop_assert_eq!(after.doer, before.doer);
            Ok(())
        })?;
    }
}
