use serde_json::Value;

use super::codex_items::{CodexError, CodexFileChange};
use super::failure_texts::UNKNOWN_TOOL_FAILURE;
use super::json_fields::join_text_blocks;
use super::shell_commands::unwrap_shell_command;
use super::tool_description::{
    DetailKind, ToolAction, describe_file_path, describe_tool_action,
    name_tool,
};
use super::tool_detail_fitting::{fit_tool_call, fit_tool_output};
use super::tool_inputs::print_tool_input;

use crate::agents::features::run_agent::{AgentEvent, ToolAnswer, ToolUse};
use crate::agents::shared::{FileChange, ToolCall, ToolOutput};

const FAILED_STATUSES: [&str; 2] = ["failed", "declined"];
pub(crate) const RESULT_CONTENT_FIELD: &str = "content";
const RUN_COMMAND: ToolAction = ToolAction {
    tool_name: "shell",
    verb: "Ran",
    detail_kind: DetailKind::Text,
};
const SEARCH_THE_WEB: ToolAction = ToolAction {
    tool_name: "web_search",
    verb: "Searched the web for",
    detail_kind: DetailKind::Text,
};
const CHANGE_FILE: ToolAction = ToolAction {
    tool_name: "apply_patch",
    verb: "Changed",
    detail_kind: DetailKind::FilePath,
};
const FAILED_PATCH_PREFIX: &str = "Could not change ";
const CHANGED_PATH_SEPARATOR: &str = ", ";
const FILE_CHANGE_VERBS: [(&str, &str); 3] = [
    ("add", "Wrote"),
    ("update", "Edited"),
    ("delete", "Deleted"),
];

pub(crate) fn run_command(
    call_id: &str,
    command: &str,
    task_folder: &str,
) -> AgentEvent {
    let script = unwrap_shell_command(command);
    let description = describe_tool_action(RUN_COMMAND, &script, task_folder);
    let call = call_tool(call_id, RUN_COMMAND.tool_name, script, task_folder);
    AgentEvent::UsedTool(ToolUse { description, call })
}

pub(crate) fn use_mcp_tool(
    call_id: &str,
    tool: &str,
    arguments: &Value,
    task_folder: &str,
) -> AgentEvent {
    let input = print_tool_input(arguments);
    let call = call_tool(call_id, tool, input, task_folder);
    let description = name_tool(tool);
    AgentEvent::UsedTool(ToolUse { description, call })
}

pub(crate) fn search_the_web(
    call_id: &str,
    query: &str,
    task_folder: &str,
) -> AgentEvent {
    let description = describe_tool_action(SEARCH_THE_WEB, query, task_folder);
    let tool_name = SEARCH_THE_WEB.tool_name;
    let call = call_tool(call_id, tool_name, query.to_owned(), task_folder);
    AgentEvent::UsedTool(ToolUse { description, call })
}

pub(crate) fn answer_tool_call(
    call_id: &str,
    output_text: String,
    status: &str,
    task_folder: &str,
) -> AgentEvent {
    let read_output = ToolOutput {
        call_id: call_id.to_owned(),
        text: output_text,
        file_diffs: Vec::new(),
    };
    AgentEvent::ToolAnswered(ToolAnswer {
        output: fit_tool_output(read_output, task_folder),
        has_failed: FAILED_STATUSES.contains(&status),
    })
}

pub(crate) fn read_mcp_answer_text(
    result: &Value,
    error: Option<&CodexError>,
) -> String {
    let error_message = error.map(|error| error.message.as_str());
    if let Some(message) = error_message.filter(|text| !text.trim().is_empty())
    {
        return message.to_owned();
    }
    let content = result.get(RESULT_CONTENT_FIELD).and_then(Value::as_array);
    join_text_blocks(content.map(Vec::as_slice).unwrap_or_default())
}

pub(crate) fn change_files(
    call_id: &str,
    changes: &[CodexFileChange],
    status: &str,
    task_folder: &str,
) -> Vec<AgentEvent> {
    if FAILED_STATUSES.contains(&status) {
        return vec![describe_failed_patch(changes, task_folder)];
    }

    let mut events = Vec::new();
    for change in changes {
        let action = choose_file_change_action(&change.kind);
        let description =
            describe_tool_action(action, &change.path, task_folder);
        let read_call = ToolCall {
            call_id: call_id.to_owned(),
            tool: CHANGE_FILE.tool_name.to_owned(),
            input: String::new(),
            file_changes: vec![FileChange {
                path: change.path.clone(),
                old_text: String::new(),
                new_text: String::new(),
            }],
        };
        let call = fit_tool_call(read_call, task_folder);
        events.push(AgentEvent::UsedTool(ToolUse { description, call }));
    }
    let answer_text = String::new();
    events.push(answer_tool_call(call_id, answer_text, status, task_folder));
    events
}

fn call_tool(
    call_id: &str,
    tool: &str,
    input: String,
    task_folder: &str,
) -> ToolCall {
    let read_call = ToolCall {
        call_id: call_id.to_owned(),
        tool: tool.to_owned(),
        input,
        file_changes: Vec::new(),
    };
    fit_tool_call(read_call, task_folder)
}

fn describe_failed_patch(
    changes: &[CodexFileChange],
    task_folder: &str,
) -> AgentEvent {
    let mut changed_paths = Vec::new();
    for change in changes {
        let changed_path = describe_file_path(&change.path, task_folder);
        if !changed_path.is_empty() {
            changed_paths.push(changed_path);
        }
    }
    if changed_paths.is_empty() {
        return AgentEvent::ToolFailed(UNKNOWN_TOOL_FAILURE.to_owned());
    }
    let named_paths = changed_paths.join(CHANGED_PATH_SEPARATOR);
    AgentEvent::ToolFailed(format!("{FAILED_PATCH_PREFIX}{named_paths}"))
}

fn choose_file_change_action(kind: &str) -> ToolAction {
    let known_verb = FILE_CHANGE_VERBS
        .iter()
        .find(|(known_kind, _)| *known_kind == kind);
    let Some((_, verb)) = known_verb else {
        return CHANGE_FILE;
    };
    ToolAction {
        verb,
        ..CHANGE_FILE
    }
}
