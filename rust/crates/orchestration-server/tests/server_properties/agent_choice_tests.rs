use axum::http::StatusCode;
use orchestration_api::catalog::SaveWorkflowRequest;
use orchestration_api::routes::{TASKS, WORKFLOWS};
use orchestration_api::work::{
    RunEvent, SaveTaskRequest, SendChatMessageRequest, TaskStart,
    UpdateTaskRequest,
};
use orchestration_core::agent_catalog::{AGENT_CATALOG, AgentOffer};
use orchestration_core::agent_choice::{AgentChoice, AgentEffort};
use orchestration_core::agent_place::AgentPlace;
use orchestration_core::device::{DeviceRole, Runner, RunnerTarget};
use orchestration_core::run::{ChatMessage, Run};
use orchestration_core::runner_agents::{AgentLoginState, RunnerAgent};
use orchestration_core::task::{Task, TaskDoer};
use orchestration_core::workflow::{AgentKind, WorkflowAgent};
use proptest::collection::vec;
use proptest::prelude::*;
use proptest::sample::select;

use crate::fixtures::{
    create_account, heartbeat_with, identity_from_seed, pair_device,
    save_task, send_heartbeat, workspace_task,
};
use crate::follow_up_fixtures::person_message;
use crate::run_fixtures::{post_events, run_path, start_claimed_run};
use crate::test_client::{TestServer, block_on};
use crate::workflow_fixtures::{release_workflow, workflow_agent};

const CASES: u32 = 12;
const RUNNER_SEED: u8 = 77;

fn known_choices() -> Vec<AgentChoice> {
    let mut choices = Vec::new();
    for offer in AGENT_CATALOG {
        choices.push(AgentChoice::plain(offer.agent));
        choices.extend(offered_choices(&offer));
    }
    choices
}

fn offered_choices(offer: &AgentOffer) -> Vec<AgentChoice> {
    let mut choices = Vec::new();
    for model in offer.models {
        choices.push(AgentChoice {
            model: Some(model.identifier.to_owned()),
            ..AgentChoice::plain(offer.agent)
        });
    }
    for effort in offer.efforts {
        choices.push(AgentChoice {
            effort: Some(effort.value),
            ..AgentChoice::plain(offer.agent)
        });
    }
    choices
}

fn foreign_choices() -> Vec<AgentChoice> {
    let mut choices = vec![AgentChoice {
        effort: Some(AgentEffort::High),
        ..AgentChoice::plain(AgentKind::GeminiCli)
    }];
    for agent_offer in AGENT_CATALOG {
        for other_offer in AGENT_CATALOG {
            if agent_offer.agent == other_offer.agent {
                continue;
            }
            for model in other_offer.models {
                choices.push(AgentChoice {
                    model: Some(model.identifier.to_owned()),
                    ..AgentChoice::plain(agent_offer.agent)
                });
            }
        }
    }
    choices
}

fn chosen_step(choice: &AgentChoice) -> WorkflowAgent {
    WorkflowAgent {
        kind: Some(choice.agent),
        model: choice.model.clone(),
        effort: choice.effort,
        ..workflow_agent("build", RunnerTarget::AnyFreeRunner)
    }
}

async fn try_saving_task(choice: AgentChoice) -> (StatusCode, Vec<Task>) {
    let test = TestServer::start();
    let account = create_account(&test).await;
    let task = Task {
        doer: TaskDoer::OneAgent(choice),
        ..workspace_task(account.workspace_id)
    };
    let start = TaskStart::Later;
    let request = SaveTaskRequest { task, start };
    let response = test.post(&account.owner, TASKS, &request).await;
    let stored_tasks = test.get(&account.owner, TASKS).await.json();
    (response.status, stored_tasks)
}

async fn try_changing_task(choice: AgentChoice) -> (StatusCode, Vec<Task>) {
    let test = TestServer::start();
    let account = create_account(&test).await;
    let first_task = workspace_task(account.workspace_id);
    let saved = save_task(&test, &account, first_task, TaskStart::Later).await;
    let path = format!("{TASKS}/{}", saved.task.id.0);
    let task = Task {
        doer: TaskDoer::OneAgent(choice),
        ..saved.task
    };
    let request = UpdateTaskRequest { task };
    let response = test.put(&account.owner, &path, &request).await;
    let stored_tasks = test.get(&account.owner, TASKS).await.json();
    (response.status, stored_tasks)
}

async fn try_saving_workflow(choice: &AgentChoice) -> StatusCode {
    let test = TestServer::start();
    let account = create_account(&test).await;
    let review = workflow_agent("review", RunnerTarget::AnyFreeRunner);
    let workflow = release_workflow(chosen_step(choice), review);
    let request = SaveWorkflowRequest { workflow };
    test.post(&account.owner, WORKFLOWS, &request).await.status
}

async fn try_sending_message(choice: AgentChoice) -> (StatusCode, Run) {
    let test = TestServer::start();
    let claimed = start_claimed_run(&test).await;
    let owner = &claimed.account.owner;
    let run_address = run_path(&claimed.run);
    let request = SendChatMessageRequest {
        message: choosing_message(&test, choice),
    };
    let messages_path = format!("{run_address}/messages");
    let response = test.post(owner, &messages_path, &request).await;
    let stored_run = test.get(owner, &run_address).await.json();
    (response.status, stored_run)
}

async fn try_relaying_message(choice: AgentChoice) -> StatusCode {
    let test = TestServer::start();
    let claimed = start_claimed_run(&test).await;
    let message = choosing_message(&test, choice);
    let events = vec![RunEvent::ChatAppended { message }];
    let (status, _run) =
        post_events(&test, &claimed.holder, &claimed.run, events).await;
    status
}

pub fn choosing_message(
    test: &TestServer,
    choice: AgentChoice,
) -> ChatMessage {
    ChatMessage {
        choice: Some(choice),
        ..person_message(test, 0)
    }
}

async fn list_reported_runners(agents: Vec<RunnerAgent>) -> Vec<Runner> {
    let test = TestServer::start();
    let account = create_account(&test).await;
    let runner = identity_from_seed(RUNNER_SEED);
    let role = DeviceRole::Runner;
    pair_device(&test, &account, &runner, "builder", role).await;
    let mut heartbeat = heartbeat_with(&[], 1, 0);
    heartbeat.agents = agents;
    send_heartbeat(&test, &runner, &heartbeat).await;
    test.get(&account.owner, "/runners").await.json()
}

fn runner_agent_strategy() -> impl Strategy<Value = RunnerAgent> {
    let agent = select(vec![
        AgentKind::ClaudeCode,
        AgentKind::Codex,
        AgentKind::GeminiCli,
    ]);
    let place = select(vec![AgentPlace::LocalProcess, AgentPlace::Container]);
    let state = select(vec![
        AgentLoginState::LoggedIn,
        AgentLoginState::NotLoggedIn,
        AgentLoginState::NotInstalled,
        AgentLoginState::Unknown,
    ]);
    (agent, place, state).prop_map(|(agent, place, state)| RunnerAgent {
        agent,
        place,
        state,
    })
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(CASES))]

    #[test]
    fn test_save_task_property_keeps_every_offered_choice(
        choice in select(known_choices()),
    ) {
        let (status, stored) = block_on(try_saving_task(choice.clone()));

        prop_assert_eq!(status, StatusCode::OK);
        prop_assert_eq!(&stored[0].doer, &TaskDoer::OneAgent(choice));
    }

    #[test]
    fn test_save_task_property_refuses_foreign_choices(
        choice in select(foreign_choices()),
    ) {
        let (status, stored) = block_on(try_saving_task(choice));

        prop_assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
        prop_assert!(stored.is_empty());
    }

    #[test]
    fn test_update_task_property_refuses_foreign_choices(
        choice in select(foreign_choices()),
    ) {
        let (status, stored) = block_on(try_changing_task(choice));

        let kept = AgentChoice::plain(AgentKind::ClaudeCode);
        prop_assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
        prop_assert_eq!(&stored[0].doer, &TaskDoer::OneAgent(kept));
    }

    #[test]
    fn test_create_workflow_property_takes_only_offered_choices(
        known in select(known_choices()),
        foreign in select(foreign_choices()),
    ) {
        let known_status = block_on(try_saving_workflow(&known));
        let foreign_status = block_on(try_saving_workflow(&foreign));

        prop_assert_eq!(known_status, StatusCode::CREATED);
        prop_assert_eq!(foreign_status, StatusCode::UNPROCESSABLE_ENTITY);
    }

    #[test]
    fn test_check_message_choice_property_takes_only_the_working_agent(
        choice in select(known_choices()),
    ) {
        let fits = choice.agent == AgentKind::ClaudeCode;
        let relayed_status = block_on(try_relaying_message(choice.clone()));
        let (status, run) = block_on(try_sending_message(choice.clone()));

        prop_assert_eq!(status.is_success(), fits);
        prop_assert_eq!(relayed_status.is_success(), fits);
        let mut stored_choices = Vec::new();
        for message in run.chat {
            stored_choices.extend(message.choice);
        }
        let expected = if fits { vec![choice] } else { Vec::new() };
        prop_assert_eq!(stored_choices, expected);
    }

    #[test]
    fn test_check_message_choice_property_refuses_foreign_choices(
        choice in select(foreign_choices()),
    ) {
        let (status, run) = block_on(try_sending_message(choice));

        prop_assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
        prop_assert!(run.chat.is_empty());
    }

    #[test]
    fn test_receive_heartbeat_property_lists_the_reported_agents(
        agents in vec(runner_agent_strategy(), 0..6),
    ) {
        let runners = block_on(list_reported_runners(agents.clone()));

        prop_assert_eq!(runners.len(), 1);
        prop_assert_eq!(&runners[0].agents, &agents);
    }
}
