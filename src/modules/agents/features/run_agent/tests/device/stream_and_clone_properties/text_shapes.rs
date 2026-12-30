use agon_modules::agents::AgentKind;
use proptest::prelude::*;
use serde_json::json;

use crate::run_agent::device::agent_streams::codex_lines::{
    agent_message, command_item, completed_line, error_line_of, started_line,
    turn_failed_line,
};
use crate::run_agent::device::claude_tool_results::{
    ToolOutcome, ToolResultContent, tool_result_line,
};
use crate::support::agent_streams::gemini_lines::{
    error_event_line, finished_line, message_line, result_line, tool_use_line,
};
use crate::support::claude_lines::assistant_line;

pub type TextLines = fn(&str) -> Vec<String>;
pub type TextShape = (AgentKind, TextLines);

const TEXT_SHAPES: [TextShape; 13] = [
    (AgentKind::ClaudeCode, claude_said),
    (AgentKind::ClaudeCode, claude_command),
    (AgentKind::ClaudeCode, claude_tool_failure),
    (AgentKind::ClaudeCode, claude_turn_failure),
    (AgentKind::Codex, codex_said),
    (AgentKind::Codex, codex_command),
    (AgentKind::Codex, codex_command_failure),
    (AgentKind::Codex, codex_error),
    (AgentKind::Codex, codex_turn_failure),
    (AgentKind::GeminiCli, gemini_said),
    (AgentKind::GeminiCli, gemini_command),
    (AgentKind::GeminiCli, gemini_error),
    (AgentKind::GeminiCli, gemini_turn_failure),
];

pub fn any_text_shape() -> impl Strategy<Value = TextShape> {
    proptest::sample::select(TEXT_SHAPES.to_vec())
}

pub fn any_colour_code() -> impl Strategy<Value = String> {
    prop_oneof![
        "\u{1b}\\[[0-9;]{0,8}m",
        "\u{1b}\\[[0-9]{0,3}[ABCDGHJK]",
        "\u{1b}\\]8;;[a-z:/.]{0,12}\u{7}",
        "\u{1b}\\]0;[a-z ]{0,10}\u{1b}\\\\",
    ]
}

fn claude_said(text: &str) -> Vec<String> {
    vec![assistant_line(&json!([{"type": "text", "text": text}]))]
}

fn claude_command(text: &str) -> Vec<String> {
    let tool_use = json!({
        "type": "tool_use",
        "name": "Bash",
        "input": {"command": text},
    });
    vec![assistant_line(&json!([tool_use]))]
}

fn claude_tool_failure(text: &str) -> Vec<String> {
    let content = ToolResultContent::Plain(text.to_owned());
    vec![tool_result_line(&content, ToolOutcome::Failed)]
}

fn claude_turn_failure(text: &str) -> Vec<String> {
    let line = json!({
        "type": "result",
        "subtype": "error_during_execution",
        "is_error": true,
        "result": text,
    });
    vec![line.to_string()]
}

fn codex_said(text: &str) -> Vec<String> {
    vec![completed_line(&agent_message(text))]
}

fn codex_command(text: &str) -> Vec<String> {
    vec![started_line(&command_item(text, "in_progress", ""))]
}

fn codex_command_failure(text: &str) -> Vec<String> {
    vec![completed_line(&command_item("cargo test", "failed", text))]
}

fn codex_error(text: &str) -> Vec<String> {
    vec![error_line_of(text)]
}

fn codex_turn_failure(text: &str) -> Vec<String> {
    vec![turn_failed_line(text)]
}

fn gemini_said(text: &str) -> Vec<String> {
    vec![message_line("assistant", text), finished_line()]
}

fn gemini_command(text: &str) -> Vec<String> {
    let parameters = json!({"command": text});
    vec![tool_use_line("run_shell_command", &parameters)]
}

fn gemini_error(text: &str) -> Vec<String> {
    vec![error_event_line("error", text)]
}

fn gemini_turn_failure(text: &str) -> Vec<String> {
    vec![result_line("error", Some(("api_error", text)))]
}
