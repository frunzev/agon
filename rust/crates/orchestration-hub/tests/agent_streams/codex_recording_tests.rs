use orchestration_core::tool_activity::{FileChange, ToolCall};
use orchestration_core::workflow::AgentKind;
use orchestration_hub::agent_event::{AgentEvent, ToolUse};

use crate::agent_streams::stream_support::{
    answered_tool, describe_container_log, error_line, fixture_lines,
    normal_line, read_container_events, strip_log_tool_details,
};

const CODEX_STREAM: &str = include_str!("../fixtures/codex_stream.jsonl");
const THREAD: &str = "0199a213-81c0-7800-8aa1-bbab2a035a53";
const TEST_FAILURE: &str =
    "FAIL src/counter.test.ts\n  counts up: expected 1, received -1\n";
const TEST_PASS: &str = "PASS src/counter.test.ts\n";
const COUNTER_FILE: &str = "hello-counter/src/counter.ts";
const COUNTER_TEST_FILE: &str = "hello-counter/src/counter.test.ts";

fn run_tests(item_id: &str) -> AgentEvent {
    AgentEvent::UsedTool(ToolUse {
        description: "Ran npm test".to_owned(),
        call: ToolCall {
            call_id: item_id.to_owned(),
            tool: "shell".to_owned(),
            input: "npm test".to_owned(),
            file_changes: Vec::new(),
        },
    })
}

fn change_file(verb: &str, path: &str) -> AgentEvent {
    AgentEvent::UsedTool(ToolUse {
        description: format!("{verb} {path}"),
        call: ToolCall {
            call_id: "item_3".to_owned(),
            tool: "apply_patch".to_owned(),
            input: String::new(),
            file_changes: vec![FileChange {
                path: path.to_owned(),
                old_text: String::new(),
                new_text: String::new(),
            }],
        },
    })
}

#[test]
fn reads_a_recorded_codex_run_into_events() {
    let lines = fixture_lines(CODEX_STREAM);

    let events = read_container_events(AgentKind::Codex, &lines);

    let expected = vec![
        AgentEvent::SessionStarted(THREAD.to_string()),
        AgentEvent::Said("I'll run the tests first.".to_string()),
        run_tests("item_2"),
        answered_tool("item_2", TEST_FAILURE, true),
        change_file("Edited", COUNTER_FILE),
        change_file("Wrote", COUNTER_TEST_FILE),
        run_tests("item_5"),
        answered_tool("item_5", TEST_PASS, false),
        AgentEvent::Said(
            "The counter counts up now and the tests pass.".to_string(),
        ),
        AgentEvent::Finished,
    ];
    assert_eq!(events, expected);
}

#[test]
fn describes_a_recorded_codex_run_as_readable_lines() {
    let lines = fixture_lines(CODEX_STREAM);

    let log_lines = describe_container_log(AgentKind::Codex, &lines);

    let expected = vec![
        normal_line(&format!("Agent started, session {THREAD}")),
        normal_line("Said: I'll run the tests first."),
        normal_line("Ran npm test"),
        error_line(
            "FAIL src/counter.test.ts counts up: expected 1, received -1",
        ),
        normal_line("Edited hello-counter/src/counter.ts"),
        normal_line("Wrote hello-counter/src/counter.test.ts"),
        normal_line("Ran npm test"),
        normal_line("PASS src/counter.test.ts"),
        normal_line("Said: The counter counts up now and the tests pass."),
        normal_line("Finished"),
    ];
    assert_eq!(strip_log_tool_details(log_lines), expected);
}
