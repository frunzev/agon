use std::path::Path;

use orchestration_core::approval::ApprovalAction;
use orchestration_core::yaml_text::is_hidden_character;

use crate::claude_control::ToolPermissionRequest;
use crate::command_label::label_shell_command;
use crate::json_fields::read_text_field;
use crate::known_tools::CLAUDE_TOOLS;
use crate::task_folder_paths::relate_to_task_folder;
use crate::text_shortening::shorten_to_characters;
use crate::tool_description::{DetailKind, read_first_line};

const SHELL_TOOL_NAME: &str = "Bash";
const DESCRIPTION_FIELD: &str = "description";
const MAXIMUM_SUMMARY_CHARACTERS: usize = 80;
const LAYOUT_CHARACTERS: [char; 2] = ['\n', '\t'];

const IMPERATIVE_VERBS: [(&str, &str); 9] = [
    ("Edit", "Edit"),
    ("MultiEdit", "Edit"),
    ("NotebookEdit", "Edit"),
    ("Write", "Write"),
    ("Read", "Read"),
    ("Grep", "Search for"),
    ("Glob", "Find files matching"),
    ("WebFetch", "Fetch"),
    ("WebSearch", "Search the web for"),
];

#[must_use]
pub fn describe_requested_action(
    request: &ToolPermissionRequest,
    task_folder: &str,
) -> ApprovalAction {
    let telling_detail = find_telling_detail(request);
    let requested_input = match telling_detail {
        Some((detail, _)) => detail.to_owned(),
        None => request.input.to_string(),
    };
    let readable_input = relate_to_task_folder(&requested_input, task_folder);
    let command = write_out_hidden_characters(&readable_input);

    let agent_description = read_agent_description(request, task_folder);
    let summary = agent_description.unwrap_or_else(|| {
        make_up_summary(&request.tool_name, telling_detail, &command)
    });

    ApprovalAction::RunCommand {
        tool: request.tool_name.clone(),
        summary,
        command,
    }
}

fn read_agent_description(
    request: &ToolPermissionRequest,
    task_folder: &str,
) -> Option<String> {
    let description = read_text_field(&request.input, DESCRIPTION_FIELD)?;
    let readable_description = relate_to_task_folder(description, task_folder);
    let summary = fit_on_one_line(&readable_description);
    if summary.is_empty() {
        return None;
    }
    Some(summary)
}

fn make_up_summary(
    tool_name: &str,
    telling_detail: Option<(&str, DetailKind)>,
    command: &str,
) -> String {
    let tool_use_label = telling_detail
        .and_then(|(_, detail_kind)| {
            label_tool_use(tool_name, command, detail_kind)
        })
        .unwrap_or_else(|| format!("Use {tool_name}"));
    fit_on_one_line(&tool_use_label)
}

fn label_tool_use(
    tool_name: &str,
    command: &str,
    detail_kind: DetailKind,
) -> Option<String> {
    if tool_name == SHELL_TOOL_NAME {
        return Some(label_shell_command(command));
    }
    let (_, verb) = IMPERATIVE_VERBS
        .iter()
        .find(|(known_tool_name, _)| *known_tool_name == tool_name)?;

    let detail = match detail_kind {
        DetailKind::FilePath => Path::new(command)
            .file_name()
            .and_then(|file_name| file_name.to_str())
            .unwrap_or(command),
        DetailKind::Text => command,
    };
    Some(format!("{verb} {detail}"))
}

fn fit_on_one_line(text: &str) -> String {
    let first_line = write_out_hidden_characters(read_first_line(text));
    shorten_to_characters(&first_line, MAXIMUM_SUMMARY_CHARACTERS)
}

fn write_out_hidden_characters(text: &str) -> String {
    let mut visible_text = String::new();
    for character in text.chars() {
        let is_layout = LAYOUT_CHARACTERS.contains(&character);
        if is_hidden_character(character) && !is_layout {
            visible_text.extend(character.escape_unicode());
        } else {
            visible_text.push(character);
        }
    }
    visible_text
}

fn find_telling_detail(
    request: &ToolPermissionRequest,
) -> Option<(&str, DetailKind)> {
    let known_tool = CLAUDE_TOOLS
        .iter()
        .find(|known_tool| known_tool.action.tool_name == request.tool_name)?;
    let detail = read_text_field(&request.input, known_tool.input_field)?;
    Some((detail, known_tool.action.detail_kind))
}
