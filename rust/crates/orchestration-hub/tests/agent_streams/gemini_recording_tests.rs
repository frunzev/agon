use orchestration_core::tool_activity::{FileChange, ToolCall};
use orchestration_core::workflow::AgentKind;
use orchestration_hub::agent_event::{AgentEvent, ToolUse};
use serde_json::json;

use crate::agent_streams::stream_support::{
    answered_tool, describe_container_log, error_line, fixture_lines,
    normal_line, read_container_events, strip_log_tool_details,
};

const GEMINI_STREAM: &str = include_str!("../fixtures/gemini_stream.jsonl");
const SESSION: &str = "c2a9e3f1-4b7d-4e2a-9f61-8d3b5a7c1e04";
const MISSING_FILE: &str = "File not found: hello-counter/src/count.ts";
const COUNTER_FILE: &str = "hello-counter/src/counter.ts";
const MISSING_READ_ID: &str = "read_file-1761815523402-0";
const COUNTER_READ_ID: &str = "read_file-1761815524015-1";
const REPLACE_ID: &str = "replace-1761815525733-2";
const SHELL_ID: &str = "run_shell_command-1761815526311-3";
const FINISHED_TOOL_TEXT: &str = "the tool finished";

fn read_file(path: &str, tool_id: &str) -> AgentEvent {
    AgentEvent::UsedTool(ToolUse {
        description: format!("Read {path}"),
        call: ToolCall {
            call_id: tool_id.to_owned(),
            tool: "read_file".to_owned(),
            input: format!("{:#}", json!({"file_path": path})),
            file_changes: Vec::new(),
        },
    })
}

fn replace_counting() -> AgentEvent {
    let parameters = json!({
        "file_path": COUNTER_FILE,
        "instruction": "Count up instead of down",
        "old_string": "count - 1",
        "new_string": "count + 1",
    });
    AgentEvent::UsedTool(ToolUse {
        description: format!("Edited {COUNTER_FILE}"),
        call: ToolCall {
            call_id: REPLACE_ID.to_owned(),
            tool: "replace".to_owned(),
            input: format!("{parameters:#}"),
            file_changes: vec![FileChange {
                path: COUNTER_FILE.to_owned(),
                old_text: "count - 1".to_owned(),
                new_text: "count + 1".to_owned(),
            }],
        },
    })
}

fn run_tests() -> AgentEvent {
    AgentEvent::UsedTool(ToolUse {
        description: "Ran npm test".to_owned(),
        call: ToolCall {
            call_id: SHELL_ID.to_owned(),
            tool: "run_shell_command".to_owned(),
            input: "npm test".to_owned(),
            file_changes: Vec::new(),
        },
    })
}

#[test]
fn reads_a_recorded_gemini_run_into_events() {
    let lines = fixture_lines(GEMINI_STREAM);

    let events = read_container_events(AgentKind::GeminiCli, &lines);

    let modified = format!(
        "Successfully modified file: {COUNTER_FILE} \
         (1 replacements)."
    );
    let expected = vec![
        AgentEvent::SessionStarted(SESSION.to_string()),
        AgentEvent::Said("I'll read the counter first.".to_string()),
        read_file("hello-counter/src/count.ts", MISSING_READ_ID),
        answered_tool(MISSING_READ_ID, MISSING_FILE, true),
        read_file(COUNTER_FILE, COUNTER_READ_ID),
        answered_tool(COUNTER_READ_ID, "", false),
        replace_counting(),
        answered_tool(REPLACE_ID, &modified, false),
        run_tests(),
        answered_tool(SHELL_ID, "PASS src/counter.test.ts", false),
        AgentEvent::Said("The counter counts up now.".to_string()),
        AgentEvent::Finished,
    ];
    assert_eq!(events, expected);
}

#[test]
fn describes_a_recorded_gemini_run_as_readable_lines() {
    let lines = fixture_lines(GEMINI_STREAM);

    let log_lines = describe_container_log(AgentKind::GeminiCli, &lines);

    let expected = vec![
        normal_line(&format!("Agent started, session {SESSION}")),
        normal_line("Said: I'll read the counter first."),
        normal_line("Read hello-counter/src/count.ts"),
        error_line(MISSING_FILE),
        normal_line("Read hello-counter/src/counter.ts"),
        normal_line(FINISHED_TOOL_TEXT),
        normal_line("Edited hello-counter/src/counter.ts"),
        normal_line(
            "Successfully modified file: hello-counter/src/counter.ts \
             (1 replacements).",
        ),
        normal_line("Ran npm test"),
        normal_line("PASS src/counter.test.ts"),
        normal_line("Said: The counter counts up now."),
        normal_line("Finished"),
    ];
    assert_eq!(strip_log_tool_details(log_lines), expected);
}
