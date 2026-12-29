use axum::http::StatusCode;
use orchestration_api::routes::TASKS;
use orchestration_api::work::{
    SaveTaskRequest, SendChatMessageRequest, TaskStart,
};
use orchestration_core::agent_choice::AgentChoice;
use orchestration_core::agent_place::AgentPlace;
use orchestration_core::agent_subscription::ExtraSubscriptionNumber;
use orchestration_core::device::{DeviceRole, RunnerTarget};
use orchestration_core::runner_agents::{AgentLoginState, RunnerAgent};
use orchestration_core::task::{Task, TaskDoer};
use orchestration_core::workflow::{AgentKind, WorkflowAgent};
use proptest::collection::vec;
use proptest::option;
use proptest::prelude::*;
use proptest::sample::select;

use crate::agent_choice_tests::choosing_message;
use crate::claim_fixtures::{FIRST_RUNNER_SEED, claim};
use crate::fixtures::{
    Account, create_account, create_project, heartbeat_with,
    identity_from_seed, one_agent_task, pair_device, save_task,
    send_heartbeat, workspace_task,
};
use crate::follow_up_fixtures::start_claimed_workspace_run;
use crate::run_fixtures::run_path;
use crate::test_client::{TestServer, block_on};
use crate::workflow_fixtures::{
    create_signed_workflow, release_workflow, workflow_agent, workflow_task,
};

const CASES: u32 = 10;
const RUNNER_SLOTS: u32 = 2;
const HIGHEST_NUMBER: u32 = 4;
const PLACES: [AgentPlace; 2] =
    [AgentPlace::LocalProcess, AgentPlace::Container];

fn any_agent() -> impl Strategy<Value = AgentKind> {
    select(vec![AgentKind::ClaudeCode, AgentKind::Codex])
}

fn any_number() -> impl Strategy<Value = ExtraSubscriptionNumber> {
    (2..=HIGHEST_NUMBER).prop_filter_map("two and up", |number| {
        ExtraSubscriptionNumber::try_from(number).ok()
    })
}

fn any_choice() -> impl Strategy<Value = AgentChoice> {
    (any_agent(), option::of(any_number())).prop_map(
        |(agent, subscription)| AgentChoice {
            subscription,
            ..AgentChoice::plain(agent)
        },
    )
}

fn any_reported_agent() -> impl Strategy<Value = RunnerAgent> {
    let state = select(vec![
        AgentLoginState::LoggedIn,
        AgentLoginState::LoggedIn,
        AgentLoginState::NotLoggedIn,
        AgentLoginState::Unknown,
    ]);
    (any_choice(), select(PLACES.to_vec()), state).prop_map(
        |(choice, place, state)| RunnerAgent {
            agent: choice.agent,
            subscription: choice.subscription,
            place,
            state,
        },
    )
}

fn logged_in_to(choice: &AgentChoice) -> RunnerAgent {
    RunnerAgent {
        agent: choice.agent,
        subscription: choice.subscription,
        place: AgentPlace::LocalProcess,
        state: AgentLoginState::LoggedIn,
    }
}

fn can_work(reported: &[RunnerAgent], choice: &AgentChoice) -> bool {
    choice.subscription.is_none() || reported.contains(&logged_in_to(choice))
}

async fn is_claimed(
    test: &TestServer,
    account: &Account,
    task: Task,
    reported: &[RunnerAgent],
) -> bool {
    let runner = identity_from_seed(FIRST_RUNNER_SEED);
    pair_device(test, account, &runner, "box", DeviceRole::Runner).await;
    let mut heartbeat = heartbeat_with(&[], RUNNER_SLOTS, 0);
    heartbeat.offers = PLACES.to_vec();
    heartbeat.agents = reported.to_vec();
    send_heartbeat(test, &runner, &heartbeat).await;
    save_task(test, account, task, TaskStart::Now).await;
    claim(test, &runner).await.assignment.is_some()
}

async fn is_one_agent_task_claimed(
    choice: AgentChoice,
    reported: &[RunnerAgent],
) -> bool {
    let test = TestServer::start();
    let account = create_account(&test).await;
    let project = create_project(&test, &account).await;
    let task = Task {
        doer: TaskDoer::OneAgent(choice),
        agent_place: None,
        ..one_agent_task(project.id, RunnerTarget::AnyFreeRunner, None)
    };
    is_claimed(&test, &account, task, reported).await
}

async fn is_workflow_task_claimed(
    choice: &AgentChoice,
    reported: &[RunnerAgent],
) -> bool {
    let test = TestServer::start();
    let account = create_account(&test).await;
    let project = create_project(&test, &account).await;
    let first = WorkflowAgent {
        kind: Some(choice.agent),
        subscription: choice.subscription,
        ..workflow_agent("build", RunnerTarget::AnyFreeRunner)
    };
    let second = workflow_agent("review", RunnerTarget::AnyFreeRunner);
    let workflow = release_workflow(first, second);
    let workflow = create_signed_workflow(&test, &account, workflow).await;
    let task = Task {
        agent_place: None,
        ..workflow_task(project.id, workflow.id)
    };
    is_claimed(&test, &account, task, reported).await
}

async fn save_placed_task(
    choice: AgentChoice,
    agent_place: Option<AgentPlace>,
) -> StatusCode {
    let test = TestServer::start();
    let account = create_account(&test).await;
    let task = Task {
        doer: TaskDoer::OneAgent(choice),
        agent_place,
        ..workspace_task(account.workspace_id)
    };
    let start = TaskStart::Later;
    let request = SaveTaskRequest { task, start };
    test.post(&account.owner, TASKS, &request).await.status
}

async fn send_message_choosing(choice: AgentChoice) -> StatusCode {
    let test = TestServer::start();
    let claimed = start_claimed_workspace_run(&test).await;
    let request = SendChatMessageRequest {
        message: choosing_message(&test, choice),
    };
    let messages_path = format!("{}/messages", run_path(&claimed.run));
    let owner = &claimed.account.owner;
    test.post(owner, &messages_path, &request).await.status
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(CASES))]

    #[test]
    fn test_keep_runners_with_subscription_property_only_logged_in_ones_work(
        choice in any_choice(),
        reported in vec(any_reported_agent(), 0..5),
    ) {
        let is_claimed =
            block_on(is_one_agent_task_claimed(choice.clone(), &reported));

        prop_assert_eq!(is_claimed, can_work(&reported, &choice));
    }

    #[test]
    fn test_is_logged_in_to_property_a_logged_in_runner_gets_the_work(
        agent in any_agent(),
        number in any_number(),
        mut reported in vec(any_reported_agent(), 0..5),
    ) {
        let choice = AgentChoice {
            subscription: Some(number),
            ..AgentChoice::plain(agent)
        };
        reported.push(logged_in_to(&choice));

        prop_assert!(block_on(is_one_agent_task_claimed(choice, &reported)));
    }

    #[test]
    fn test_find_step_subscription_property_each_step_names_its_own(
        choice in any_choice(),
        reported in vec(any_reported_agent(), 0..5),
    ) {
        let is_claimed =
            block_on(is_workflow_task_claimed(&choice, &reported));

        prop_assert_eq!(is_claimed, can_work(&reported, &choice));
    }

    #[test]
    fn test_check_subscription_place_property_no_container_for_one_more(
        choice in any_choice(),
        agent_place in option::of(select(PLACES.to_vec())),
    ) {
        let is_extra = choice.subscription.is_some();

        let status = block_on(save_placed_task(choice, agent_place));

        let is_in_container = agent_place == Some(AgentPlace::Container);
        let expected = if is_extra && is_in_container {
            StatusCode::UNPROCESSABLE_ENTITY
        } else {
            StatusCode::OK
        };
        prop_assert_eq!(status, expected);
    }

    #[test]
    fn test_find_new_agent_property_a_workspace_chat_keeps_its_subscription(
        choice in any_choice(),
    ) {
        let working = AgentChoice::plain(AgentKind::ClaudeCode);
        let fits = choice.has_same_subscription(&working);

        let status = block_on(send_message_choosing(choice));

        prop_assert_eq!(status.is_success(), fits);
    }
}
