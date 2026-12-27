use std::sync::Arc;

use orchestration_api::work::{FollowUp, RunAssignment};
use orchestration_core::agent_choice::{AgentChoice, AgentEffort};
use orchestration_core::task::TaskDoer;
use orchestration_core::workflow::AgentKind;
use orchestration_runner::run_executor::RunOutcome;

use crate::assignments::{assignment_for, task_for};
use crate::executor_support::{RUN_NUMBER, execute_with_git_pusher};
use crate::fake_agent::{
    local_configuration, prepare_agent_folders, read_calls, read_choices,
};
use crate::fake_server::FakeServer;
use crate::support::TestResult;

const WORKING_TITLE: &str = "long-job\nplease-work";
const WORKING_REPLY: &str = "working on long-job";
const NEXT_MESSAGE: &str = "go-on";
const KEPT_SESSION: &str = "session-long-job";

struct ChosenRun {
    calls: Vec<String>,
    choices: Vec<String>,
}

fn chosen(agent: AgentKind, model: &str, effort: AgentEffort) -> AgentChoice {
    AgentChoice {
        agent,
        subscription: None,
        model: Some(model.to_owned()),
        effort: Some(effort),
    }
}

fn assign(choice: &AgentChoice) -> TestResult<RunAssignment> {
    let doer = TaskDoer::OneAgent(choice.clone());
    let task = task_for(RUN_NUMBER, WORKING_TITLE, doer);
    assignment_for(task, None, Vec::new(), RUN_NUMBER)
}

async fn run_with_server(
    assignment: RunAssignment,
    server: FakeServer,
) -> TestResult<ChosenRun> {
    let folders = prepare_agent_folders()?;
    let configuration = local_configuration(&folders, 1)?;

    let outcome =
        execute_with_git_pusher(&Arc::new(server), &configuration, assignment)
            .await?;

    assert_eq!(outcome, RunOutcome::Finished);
    Ok(ChosenRun {
        calls: read_calls(&folders)?,
        choices: read_choices(&folders)?,
    })
}

async fn send_while_working(
    task_choice: &AgentChoice,
    message_choice: &AgentChoice,
) -> TestResult<ChosenRun> {
    let server = FakeServer::with_queue(Vec::new())
        .with_user_messages_once_logged(WORKING_REPLY, &[NEXT_MESSAGE])
        .with_message_choice(message_choice);
    run_with_server(assign(task_choice)?, server).await
}

#[tokio::test(flavor = "multi_thread")]
async fn a_changed_choice_resumes_working_claude_code() -> TestResult<()> {
    let agent = AgentKind::ClaudeCode;
    let first = chosen(agent, "claude-opus-5-6", AgentEffort::High);
    let next = chosen(agent, "claude-sonnet-5-6", AgentEffort::Low);

    let run = send_while_working(&first, &next).await?;

    assert_eq!(run.calls, ["long-job none", "go-on session-long-job"]);
    let expected = [
        "long-job claude-opus-5-6 high",
        "go-on claude-sonnet-5-6 low",
    ];
    assert_eq!(run.choices, expected);
    Ok(())
}

#[tokio::test(flavor = "multi_thread")]
async fn an_unchanged_choice_stays_in_the_live_session() -> TestResult<()> {
    let agent = AgentKind::ClaudeCode;
    let choice = chosen(agent, "claude-opus-5-6", AgentEffort::High);

    let run = send_while_working(&choice, &choice).await?;

    assert_eq!(run.calls, ["long-job none", "go-on same-process"]);
    assert_eq!(run.choices, ["long-job claude-opus-5-6 high"]);
    Ok(())
}

#[tokio::test(flavor = "multi_thread")]
async fn a_changed_choice_resumes_working_codex() -> TestResult<()> {
    let agent = AgentKind::Codex;
    let first = AgentChoice::plain(agent);
    let next = chosen(agent, "gpt-6.3-astra", AgentEffort::ExtraHigh);

    let run = send_while_working(&first, &next).await?;

    assert_eq!(run.calls, ["long-job none", "go-on thread-long-job"]);
    let expected = ["long-job default default", "go-on gpt-6.3-astra xhigh"];
    assert_eq!(run.choices, expected);
    Ok(())
}

#[tokio::test(flavor = "multi_thread")]
async fn a_follow_up_resumes_with_the_choice_of_the_message() -> TestResult<()>
{
    let agent = AgentKind::ClaudeCode;
    let next = chosen(agent, "claude-haiku-5-5", AgentEffort::Medium);
    let mut assignment = assign(&AgentChoice::plain(agent))?;
    assignment.run.agent_session = Some(KEPT_SESSION.to_owned());
    assignment.follow_up = Some(FollowUp {
        answered_user_messages: 0,
    });
    let server = FakeServer::with_queue(Vec::new())
        .with_user_messages(&[NEXT_MESSAGE])
        .with_message_choice(&next);

    let run = run_with_server(assignment, server).await?;

    assert_eq!(run.calls, ["go-on session-long-job"]);
    assert_eq!(run.choices, ["go-on claude-haiku-5-5 medium"]);
    Ok(())
}
