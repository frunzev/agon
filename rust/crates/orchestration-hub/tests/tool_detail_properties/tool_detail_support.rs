use std::path::Path;

use orchestration_core::tool_activity::{ToolCall, ToolOutput};
use orchestration_core::workflow::AgentKind;
use orchestration_hub::agent_event::{AgentEvent, ToolAnswer, ToolUse};
use orchestration_hub::agent_output::AgentOutputReader;
use proptest::prelude::*;
use serde_json::{Value, json};

use crate::claude_lines::assistant_line;
use crate::claude_tool_results::user_line;

pub const TASK_FOLDER: &str = "/workspace";
pub const MAXIMUM_INPUT_CHARACTERS: usize = 16_000;
pub const MAXIMUM_FILE_TEXT_CHARACTERS: usize = 16_000;
pub const MAXIMUM_OUTPUT_CHARACTERS: usize = 4_000;
pub const UNKNOWN_TOOL_FAILURE: &str = "the tool failed";
const SHORTENED_MARKER: char = '…';
const LONGEST_REPEAT_COUNT: usize = 2_600;

pub fn read_events(agent: AgentKind, lines: &[String]) -> Vec<AgentEvent> {
    let task_folder = Path::new(TASK_FOLDER);
    let mut reader = AgentOutputReader::new(agent, task_folder);
    let mut agent_events = Vec::new();
    for line in lines {
        let (next_reader, line_events) = reader.read_line(line);
        reader = next_reader;
        agent_events.extend(line_events);
    }
    agent_events.extend(reader.read_end_of_output());
    agent_events
}

pub fn read_single_claude_call(
    line: String,
) -> Result<ToolCall, TestCaseError> {
    let agent_events = read_events(AgentKind::ClaudeCode, &[line]);
    let calls = read_tool_calls(&agent_events);
    match calls.as_slice() {
        [call] => Ok(call.clone()),
        _ => Err(TestCaseError::fail(format!("{calls:?}"))),
    }
}

pub fn read_tool_uses(agent_events: &[AgentEvent]) -> Vec<ToolUse> {
    let mut tool_uses = Vec::new();
    for agent_event in agent_events {
        if let AgentEvent::UsedTool(tool_use) = agent_event {
            tool_uses.push(tool_use.clone());
        }
    }
    tool_uses
}

pub fn read_tool_calls(agent_events: &[AgentEvent]) -> Vec<ToolCall> {
    let mut tool_calls = Vec::new();
    for tool_use in read_tool_uses(agent_events) {
        tool_calls.push(tool_use.call);
    }
    tool_calls
}

pub fn read_tool_answers(agent_events: &[AgentEvent]) -> Vec<ToolAnswer> {
    let mut tool_answers = Vec::new();
    for agent_event in agent_events {
        if let AgentEvent::ToolAnswered(tool_answer) = agent_event {
            tool_answers.push(tool_answer.clone());
        }
    }
    tool_answers
}

pub fn read_tool_outputs(agent_events: &[AgentEvent]) -> Vec<ToolOutput> {
    let mut tool_outputs = Vec::new();
    for tool_answer in read_tool_answers(agent_events) {
        tool_outputs.push(tool_answer.output);
    }
    tool_outputs
}

pub fn is_capped_copy(shown: &str, original: &str, maximum: usize) -> bool {
    if original.chars().count() <= maximum {
        return shown == original;
    }
    let Some(kept) = shown.strip_suffix(SHORTENED_MARKER) else {
        return false;
    };
    shown.chars().count() <= maximum && original.starts_with(kept)
}

pub fn any_plain_text() -> impl Strategy<Value = String> {
    "(\\PC|\n|\t){0,40}"
}

pub fn any_long_text() -> impl Strategy<Value = String> {
    let piece = "(\\PC|\n){1,8}";
    (piece, 0..LONGEST_REPEAT_COUNT)
        .prop_map(|(piece, repeat_count)| piece.repeat(repeat_count))
}

pub fn any_call_id() -> impl Strategy<Value = String> {
    prop_oneof!["toolu_[a-zA-Z0-9]{1,24}", "\\PC{0,30}"]
}

pub fn any_tool_name() -> impl Strategy<Value = String> {
    "[a-zA-Z_][a-zA-Z0-9_.:-]{0,30}"
}

pub fn any_relative_path() -> impl Strategy<Value = String> {
    let segment = concat!(
        "[a-zA-Z0-9é中_-]",
        "([a-zA-Z0-9é中_. -]{0,8}[a-zA-Z0-9é中_-])?"
    );
    proptest::collection::vec(segment, 1..5)
        .prop_map(|segments| segments.join("/"))
}

pub fn inside_task_folder(relative_path: &str) -> String {
    format!("{TASK_FOLDER}/{relative_path}")
}

pub fn codex_command_item(
    item_id: &str,
    command: &str,
    status: &str,
    output: &str,
) -> Value {
    json!({
        "id": item_id,
        "type": "command_execution",
        "command": command,
        "aggregated_output": output,
        "exit_code": null,
        "status": status,
    })
}

pub fn claude_tool_use_line(
    call_id: Option<&str>,
    tool_name: &str,
    input: &Value,
) -> String {
    let mut block = json!({
        "type": "tool_use",
        "name": tool_name,
        "input": input,
    });
    if let Some(call_id) = call_id {
        block["id"] = json!(call_id);
    }
    assistant_line(&json!([block]))
}

pub fn claude_tool_result_block(
    call_id: Option<&str>,
    content: &Value,
    is_error: &Value,
) -> Value {
    let mut block = json!({"type": "tool_result", "content": content});
    if let Some(call_id) = call_id {
        block["tool_use_id"] = json!(call_id);
    }
    if !is_error.is_null() {
        block["is_error"] = is_error.clone();
    }
    block
}

pub fn claude_tool_result_line(blocks: &[Value]) -> String {
    user_line(&Value::Array(blocks.to_vec()))
}
