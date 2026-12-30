use serde::Deserialize;
use serde_json::Value;

use super::codex_tool_events::{
    RESULT_CONTENT_FIELD, answer_tool_call, change_files,
    read_mcp_answer_text, run_command, search_the_web, use_mcp_tool,
};
use super::failure_texts::{UNKNOWN_AGENT_ERROR, choose_given_text};
use super::shown_pictures::describe_shown_pictures;

use crate::agents::features::run_agent::AgentEvent;

#[derive(Debug, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub(crate) enum CodexItem {
    AgentMessage {
        #[serde(default)]
        text: String,
    },
    CommandExecution {
        #[serde(default)]
        id: String,
        #[serde(default)]
        command: String,
        #[serde(default)]
        aggregated_output: String,
        #[serde(default)]
        status: String,
    },
    FileChange {
        #[serde(default)]
        id: String,
        #[serde(default)]
        changes: Vec<CodexFileChange>,
        #[serde(default)]
        status: String,
    },
    McpToolCall {
        #[serde(default)]
        id: String,
        #[serde(default)]
        tool: String,
        #[serde(default)]
        arguments: Value,
        #[serde(default)]
        result: Value,
        error: Option<CodexError>,
        #[serde(default)]
        status: String,
    },
    WebSearch {
        #[serde(default)]
        id: String,
        #[serde(default)]
        query: String,
    },
    Error {
        #[serde(default)]
        message: String,
    },
    #[serde(other)]
    Other,
}

#[derive(Debug, Deserialize)]
pub(crate) struct CodexFileChange {
    #[serde(default)]
    pub(crate) path: String,
    #[serde(default)]
    pub(crate) kind: String,
}

#[derive(Debug, Default, Deserialize)]
pub(crate) struct CodexError {
    #[serde(default)]
    pub(crate) message: String,
}

pub(crate) fn describe_started_item(
    item: &CodexItem,
    task_folder: &str,
) -> Vec<AgentEvent> {
    match item {
        CodexItem::CommandExecution { id, command, .. } => {
            vec![run_command(id, command, task_folder)]
        }
        CodexItem::McpToolCall {
            id,
            tool,
            arguments,
            ..
        } => vec![use_mcp_tool(id, tool, arguments, task_folder)],
        _ => Vec::new(),
    }
}

pub(crate) fn describe_completed_item(
    item: &CodexItem,
    task_folder: &str,
) -> Vec<AgentEvent> {
    match item {
        CodexItem::AgentMessage { text } => describe_agent_message(text),
        CodexItem::CommandExecution {
            id,
            aggregated_output,
            status,
            ..
        } => {
            let output_text = aggregated_output.clone();
            vec![answer_tool_call(id, output_text, status, task_folder)]
        }
        CodexItem::FileChange {
            id,
            changes,
            status,
        } => change_files(id, changes, status, task_folder),
        CodexItem::McpToolCall {
            id,
            result,
            error,
            status,
            ..
        } => {
            let output_text = read_mcp_answer_text(result, error.as_ref());
            let answer =
                answer_tool_call(id, output_text, status, task_folder);
            let mut events = vec![answer];
            events.extend(describe_shown_pictures(
                result.get(RESULT_CONTENT_FIELD),
            ));
            events
        }
        CodexItem::WebSearch { id, query } => {
            vec![search_the_web(id, query, task_folder)]
        }
        CodexItem::Error { message } => {
            let error = choose_given_text(&[message], UNKNOWN_AGENT_ERROR);
            vec![AgentEvent::ToolFailed(error)]
        }
        CodexItem::Other => Vec::new(),
    }
}

fn describe_agent_message(text: &str) -> Vec<AgentEvent> {
    let said = text.trim();
    if said.is_empty() {
        return Vec::new();
    }
    vec![AgentEvent::Said(said.to_string())]
}
