use agon_modules::agents::{AgentChoice, AgentKind, describe_agent_kind};
use agon_modules::tasks::{Run, SendChatMessageRequest};
use agon_modules::workflows::{StepKind, Workflow};
use axum::http::StatusCode;
use proptest::collection::vec;
use proptest::prelude::*;
use proptest::sample::select;

use crate::support::server_properties::agent_choice_tests::choosing_message;
use crate::support::server_properties::branching_fixtures::{
    branching_workflow, claim_step, read_run, start_branching_run,
};
use crate::support::server_properties::run_fixtures::run_path;
use crate::support::server_properties::test_client::{
    TestResponse, TestServer, block_on,
};

const CHOICE_CASES: u32 = 6;
const RUNNER_COUNT: u8 = 1;
const RUNNER_SLOTS: u32 = 1;
const STEP_NAMES: [&str; 3] = ["plan", "build", "review"];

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

async fn send_choosing_message(
    agent_kinds: &[AgentKind],
    choice: &AgentChoice,
) -> (TestResponse, Run) {
    let test = TestServer::start();
    let workflow = workflow_worked_by(agent_kinds);
    let started =
        start_branching_run(&test, workflow, RUNNER_COUNT, RUNNER_SLOTS).await;
    let claimed = claim_step(&test, &started.runners[0]).await;
    assert!(claimed.is_some(), "the runner works on the run");

    let request = SendChatMessageRequest {
        message: choosing_message(&test, choice.clone()),
        task_proof: None,
    };
    let messages_path = format!("{}/messages", run_path(&started.run));
    let owner = &started.account.owner;
    let sent = test.post(owner, &messages_path, &request).await;
    (sent, read_run(&test, &started.account, &started.run).await)
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(CHOICE_CASES))]

    #[test]
    fn test_works_on_run_property_only_agents_of_the_workflow_are_asked(
        agent_kinds in vec(agent_kind_strategy(), 1..=STEP_NAMES.len()),
        chosen_kind in agent_kind_strategy(),
    ) {
        let choice = AgentChoice::plain(chosen_kind);

        let (sent, stored_run) =
            block_on(send_choosing_message(&agent_kinds, &choice));

        let chat = &stored_run.chat;
        if agent_kinds.contains(&chosen_kind) {
            prop_assert_eq!(sent.status, StatusCode::OK);
            prop_assert_eq!(chat.len(), 1);
            prop_assert_eq!(chat[0].choice.as_ref(), Some(&choice));
        } else {
            let agent_name = describe_agent_kind(chosen_kind);
            prop_assert_eq!(sent.status, StatusCode::UNPROCESSABLE_ENTITY);
            prop_assert_eq!(
                sent.error_message(),
                format!("{agent_name} does not work on this run")
            );
            prop_assert!(chat.is_empty());
        }
    }
}
