use std::future::{pending, ready};
use std::path::Path;

use orchestration_api::work::RunEvent;
use orchestration_core::identifiers::RunId;
use orchestration_core::workflow::AgentKind;
use orchestration_hub::agent_output::AgentOutputReader;
use orchestration_hub::workspace_mounts::CONTAINER_WORKSPACE_DIRECTORY;
use orchestration_runner::output_relay::{
    RelayEnding, RelayedOutput, relay_agent_output,
};
use orchestration_runner::user_message_watch::NewUserMessages;
use proptest::collection::vec;
use proptest::prelude::*;
use serde_json::json;
use tokio::runtime::Runtime;
use tokio::sync::mpsc::unbounded_channel;
use uuid::Uuid;

use crate::event_queries::{
    chat_texts, count_read_messages, log_texts, talking_steps,
};
use crate::fake_agent_lines::{
    FakeAgentLine, any_fake_agent_line, reads_as_json, render_line,
};
use crate::fake_server::FakeServer;
use crate::speech_relay_properties::speech_relay_support::{
    RelayedRun, any_agent, any_session, gemini_init_line,
    relay_until_output_ends,
};
use crate::support::{TestResult, to_case_error};

type PostedEvent = (&'static str, String);

const STEP_NAME: &str = "claude-code";
const RUN_NUMBER: u128 = 0x5151;

fn describe_expected_events(lines: &[FakeAgentLine]) -> Vec<PostedEvent> {
    let mut expected = Vec::new();
    for line in lines {
        match line {
            FakeAgentLine::Said(text) => {
                expected.push(("log", format!("Said: {text}")));
                expected.push(("chat", text.clone()));
            }
            FakeAgentLine::UsedBash(command) => {
                let description = format!("Ran {command}");
                expected.push(("log", description.clone()));
                expected.push(("chat", description));
            }
            FakeAgentLine::ToolError(error) => {
                expected.push(("error", error.clone()));
            }
            FakeAgentLine::Session(session) => {
                let started = format!("Agent started, session {session}");
                expected.push(("log", started));
                expected.push(("session", session.clone()));
            }
            FakeAgentLine::Finished => {
                expected.push(("log", "Finished".to_string()));
            }
            FakeAgentLine::Plain(text) if !text.trim().is_empty() => {
                expected.push(("log", text.trim_end().to_string()));
                expected.push(("chat", text.trim_end().to_string()));
            }
            FakeAgentLine::Plain(_) => {}
        }
    }
    expected
}

fn describe_posted_events(events: &[RunEvent]) -> Vec<PostedEvent> {
    let mut posted = Vec::new();
    for event in events {
        match event {
            RunEvent::LogAppended { line } if line.is_error => {
                posted.push(("error", line.text.clone()));
            }
            RunEvent::LogAppended { line } => {
                posted.push(("log", line.text.clone()));
            }
            RunEvent::ChatAppended { message } => {
                posted.push(("chat", message.text.clone()));
            }
            RunEvent::SessionStarted { session, .. } => {
                posted.push(("session", session.clone()));
            }
            _ => posted.push(("other", String::new())),
        }
    }
    posted
}

fn find_last_said(lines: &[FakeAgentLine]) -> Option<String> {
    let mut last_said = None;
    for line in lines {
        match line {
            FakeAgentLine::Said(text) => last_said = Some(text.clone()),
            FakeAgentLine::Plain(text) if !text.trim().is_empty() => {
                last_said = Some(text.trim_end().to_string());
            }
            _ => {}
        }
    }
    last_said
}

fn find_last_session(lines: &[FakeAgentLine]) -> Option<String> {
    let mut last_session = None;
    for line in lines {
        if let FakeAgentLine::Session(session) = line {
            last_session = Some(session.clone());
        }
    }
    last_session
}

fn any_output_line() -> impl Strategy<Value = String> {
    prop_oneof![
        any::<String>(),
        any_fake_agent_line().prop_map(|line| render_line(&line)),
    ]
}

fn read_in_container(agent: AgentKind) -> AgentOutputReader {
    AgentOutputReader::new(agent, Path::new(CONTAINER_WORKSPACE_DIRECTORY))
}

fn gemini_speech_line(part: &str) -> String {
    json!({
        "type": "message",
        "role": "assistant",
        "content": part,
        "delta": true,
    })
    .to_string()
}

fn announce_session(agent: AgentKind, session: &str) -> String {
    match agent {
        AgentKind::ClaudeCode => {
            render_line(&FakeAgentLine::Session(session.to_owned()))
        }
        AgentKind::Codex => {
            json!({"type": "thread.started", "thread_id": session}).to_string()
        }
        AgentKind::GeminiCli => gemini_init_line(session),
    }
}

fn relay_turn_start(
    agent: AgentKind,
    session: &str,
    answered_messages: usize,
) -> TestResult<Vec<RunEvent>> {
    let server = FakeServer::with_queue(Vec::new());
    let run_id = RunId(Uuid::from_u128(RUN_NUMBER));
    let (sender, mut receiver) = unbounded_channel();
    sender.send(announce_session(agent, session))?;
    drop(sender);

    let runtime = Runtime::new()?;
    runtime.block_on(relay_agent_output(
        &server,
        run_id,
        STEP_NAME,
        RelayedOutput::new(read_in_container(agent), answered_messages),
        &mut receiver,
        pending::<()>(),
        pending::<NewUserMessages>(),
    ))?;
    Ok(server.events_of(run_id))
}

fn relay_lines(lines: &[String]) -> TestResult<RelayedRun> {
    relay_until_output_ends(AgentKind::ClaudeCode, lines)
}

#[tokio::test]
async fn stops_relaying_as_soon_as_the_run_is_cancelled() -> TestResult<()> {
    let server = FakeServer::with_queue(Vec::new());
    let run_id = RunId(Uuid::from_u128(RUN_NUMBER));
    let (sender, mut receiver) = unbounded_channel();
    sender.send("still working".to_string())?;

    let ending = relay_agent_output(
        &server,
        run_id,
        STEP_NAME,
        RelayedOutput::new(read_in_container(AgentKind::ClaudeCode), 0),
        &mut receiver,
        ready(()),
        pending::<NewUserMessages>(),
    )
    .await?;

    assert_eq!(ending, RelayEnding::Cancelled);
    let no_events: Vec<RunEvent> = Vec::new();
    assert_eq!(server.events_of(run_id), no_events);
    Ok(())
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(6))]

    #[test]
    fn test_relay_agent_output_property_logs_readable_lines_in_order(
        fake_lines in vec(any_fake_agent_line(), 0..12),
    ) {
        let lines: Vec<String> = fake_lines.iter().map(render_line).collect();

        let (ending, events) = relay_lines(&lines).map_err(to_case_error)?;

        prop_assert_eq!(
            describe_posted_events(&events),
            describe_expected_events(&fake_lines)
        );
        let RelayEnding::OutputEnded(transcript) = ending else {
            return Err(TestCaseError::fail("the relay was cancelled"));
        };
        prop_assert_eq!(transcript.final_message, find_last_said(&fake_lines));
        prop_assert_eq!(transcript.session, find_last_session(&fake_lines));
    }

    #[test]
    fn test_relay_agent_output_property_every_agent_reports_what_it_read(
        agent in any_agent(),
        session in any_session(),
        answered_messages in 1_usize..9,
    ) {
        let events = relay_turn_start(agent, &session, answered_messages)
            .map_err(to_case_error)?;

        prop_assert_eq!(count_read_messages(&events), vec![answered_messages]);
        prop_assert_eq!(talking_steps(&events), vec![STEP_NAME, STEP_NAME]);
    }

    #[test]
    fn test_relay_agent_output_property_never_logs_raw_json(
        lines in vec(any_output_line(), 0..8),
    ) {
        let (ending, events) = relay_lines(&lines).map_err(to_case_error)?;

        prop_assert!(matches!(ending, RelayEnding::OutputEnded(_)));
        for log_text in log_texts(&events) {
            prop_assert!(!reads_as_json(&log_text));
            prop_assert!(!log_text.trim().is_empty());
        }
    }

    #[test]
    fn test_relay_agent_output_property_gemini_speech_is_one_message(
        parts in vec("[a-zA-Z0-9,.']{1,8}( [a-zA-Z0-9,.']{1,8})?", 1..6),
    ) {
        let mut lines: Vec<String> =
            parts.iter().map(|part| gemini_speech_line(part)).collect();
        lines.push(json!({"type": "result", "status": "success"}).to_string());

        let (ending, events) =
            relay_until_output_ends(AgentKind::GeminiCli, &lines)
                .map_err(to_case_error)?;

        let speech = parts.concat();
        let RelayEnding::OutputEnded(transcript) = ending else {
            return Err(TestCaseError::fail("the relay was cancelled"));
        };
        prop_assert_eq!(chat_texts(&events), vec![speech.clone()]);
        prop_assert_eq!(transcript.final_message, Some(speech));
    }
}
