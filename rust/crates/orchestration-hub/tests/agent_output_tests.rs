mod agent_reading;
mod claude_stream_events;

use agent_reading::parse_agent_line;
use claude_stream_events::expected_claude_stream_events;
use orchestration_core::workflow::AgentKind;
use orchestration_hub::agent_event::AgentEvent;

const CLAUDE_STREAM: &str = include_str!("fixtures/claude_stream.jsonl");

const FAILED_RESULT_LINE: &str = concat!(
    r#"{"type":"result","subtype":"error_max_turns","is_error":true,"#,
    r#""duration_ms":91234,"num_turns":30,"#,
    r#""session_id":"5f0c3e2a-9b1d-4c7e-8a6f-2d4b1e9c7a30","#,
    r#""total_cost_usd":0.41,"permission_denials":[]}"#,
);

#[test]
fn parses_a_realistic_claude_stream_into_events() {
    let mut events = Vec::new();
    for line in CLAUDE_STREAM.lines() {
        events.extend(parse_agent_line(AgentKind::ClaudeCode, line));
    }

    assert_eq!(events, expected_claude_stream_events());
}

#[test]
fn reports_a_failed_result_by_its_subtype() {
    let events = parse_agent_line(AgentKind::ClaudeCode, FAILED_RESULT_LINE);

    assert_eq!(events, vec![AgentEvent::Failed("error_max_turns".into())]);
}
