use axum::http::StatusCode;
use orchestration_api::work::{RunEvent, SendChatMessageRequest};
use orchestration_core::agent_choice::AgentChoice;
use orchestration_core::agent_kind_label::describe_agent_kind;
use orchestration_core::run::Run;
use orchestration_core::workflow::{AgentKind, StepKind, Workflow};
use proptest::collection::vec;
use proptest::prelude::*;
use proptest::sample::select;

use crate::agent_choice_tests::choosing_message;
use crate::branching_fixtures::{
    branching_workflow, claim_step, read_run, start_branching_run,
};
use crate::run_fixtures::{post_events, run_path};
use crate::test_client::{TestResponse, TestServer, block_on};

const CHOICE_CASES: u32 = 12;
const RUNNER_COUNT: u8 = 1;
const RUNNER_SLOTS: u32 = 1;
const STEP_NAMES: [&str; 3] = ["plan", "build", "review"];

#[derive(Debug)]
struct ChosenMessages {
    relayed_status: StatusCode,
    sent: TestResponse,
    stored_run: Run,
}

fn agent_kind_strategy() -> impl Strategy<Value = AgentKind> {
    select(vec![
        AgentKind::ClaudeCode,
        AgentKind::Codex,
        AgentKind::GeminiCli,
    ])
}

fn workflow_worked_by(agent_kinds: &[AgentKind]) -> Workflow {
    let mut steps = Vec::new();
    for step_name in STEP_NAMES.iter().take(agent_kinds.len()) {
        steps.push((*step_name, StepKind::Agent));
    }
    let mut workflow = branching_workflow(&steps, &[]);
    for (agent, agent_kind) in workflow.agents.iter_mut().zip(agent_kinds) {
        agent.kind = Some(*agent_kind);
    }
    workflow
}

async fn relay_and_send(
    agent_kinds: &[AgentKind],
    choice: &AgentChoice,
) -> ChosenMessages {
    let test = TestServer::start();
    let workflow = workflow_worked_by(agent_kinds);
    let started =
        start_branching_run(&test, workflow, RUNNER_COUNT, RUNNER_SLOTS).await;
    let runner = &started.runners[0];
    let claimed = claim_step(&test, runner).await;
    assert!(claimed.is_some(), "the runner works on the run");

    let relayed_message = choosing_message(&test, choice.clone());
    let events = vec![RunEvent::ChatAppended {
        message: relayed_message,
    }];
    let (relayed_status, _run) =
        post_events(&test, runner, &started.run, events).await;

    let request = SendChatMessageRequest {
        message: choosing_message(&test, choice.clone()),
    };
    let messages_path = format!("{}/messages", run_path(&started.run));
    let owner = &started.account.owner;
    let sent = test.post(owner, &messages_path, &request).await;
    ChosenMessages {
        relayed_status,
        sent,
        stored_run: read_run(&test, &started.account, &started.run).await,
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(CHOICE_CASES))]

    #[test]
    fn test_works_on_run_property_only_agents_of_the_workflow_are_asked(
        agent_kinds in vec(agent_kind_strategy(), 1..=STEP_NAMES.len()),
        chosen_kind in agent_kind_strategy(),
    ) {
        let choice = AgentChoice::plain(chosen_kind);

        let messages = block_on(relay_and_send(&agent_kinds, &choice));

        let chat = &messages.stored_run.chat;
        if agent_kinds.contains(&chosen_kind) {
            prop_assert_eq!(messages.relayed_status, StatusCode::OK);
            prop_assert_eq!(messages.sent.status, StatusCode::OK);
            prop_assert_eq!(chat.len(), 2);
            for message in chat {
                prop_assert_eq!(message.choice.as_ref(), Some(&choice));
            }
        } else {
            let refused = StatusCode::UNPROCESSABLE_ENTITY;
            let agent_name = describe_agent_kind(chosen_kind);
            prop_assert_eq!(messages.relayed_status, refused);
            prop_assert_eq!(messages.sent.status, refused);
            prop_assert_eq!(
                messages.sent.error_message(),
                format!("{agent_name} does not work on this run")
            );
            prop_assert!(chat.is_empty());
        }
    }
}
