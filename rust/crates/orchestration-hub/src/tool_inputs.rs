use orchestration_core::tool_activity::{FileChange, ToolCall};
use serde_json::Value;

use crate::json_fields::read_text_field;
use crate::tool_detail_fitting::fit_tool_call;

const COMMAND_FIELD: &str = "command";
const OLD_TEXT_FIELD: &str = "old_string";
const NEW_TEXT_FIELD: &str = "new_string";
const EDITS_FIELD: &str = "edits";

#[derive(Clone, Copy)]
pub(crate) enum InputShape {
    Plain,
    ShellCommand,
    Replacement {
        path_field: &'static str,
    },
    Replacements {
        path_field: &'static str,
    },
    WrittenText {
        path_field: &'static str,
        text_field: &'static str,
    },
}

pub(crate) struct ShapedTool {
    pub(crate) tool_name: &'static str,
    pub(crate) shape: InputShape,
}

pub(crate) struct GivenToolCall<'call> {
    pub(crate) call_id: &'call str,
    pub(crate) tool_name: &'call str,
    pub(crate) input: &'call Value,
}

pub(crate) fn read_tool_call(
    shaped_tools: &[ShapedTool],
    given_call: &GivenToolCall,
    task_folder: &str,
) -> ToolCall {
    let shape = shaped_tools
        .iter()
        .find(|shaped_tool| shaped_tool.tool_name == given_call.tool_name)
        .map_or(InputShape::Plain, |shaped_tool| shaped_tool.shape);

    let read_call = ToolCall {
        call_id: given_call.call_id.to_owned(),
        tool: given_call.tool_name.to_owned(),
        input: read_input_text(shape, given_call.input),
        file_changes: read_file_changes(shape, given_call.input),
    };
    fit_tool_call(read_call, task_folder)
}

pub(crate) fn print_tool_input(input: &Value) -> String {
    if input.is_null() {
        return String::new();
    }
    format!("{input:#}")
}

fn read_input_text(shape: InputShape, input: &Value) -> String {
    let command = read_text_field(input, COMMAND_FIELD);
    match (shape, command) {
        (InputShape::ShellCommand, Some(command)) => command.to_owned(),
        _ => print_tool_input(input),
    }
}

fn read_file_changes(shape: InputShape, input: &Value) -> Vec<FileChange> {
    match shape {
        InputShape::Plain | InputShape::ShellCommand => Vec::new(),
        InputShape::Replacement { path_field } => {
            replace_texts(input, path_field, std::slice::from_ref(input))
        }
        InputShape::Replacements { path_field } => {
            let edits = input.get(EDITS_FIELD).and_then(Value::as_array);
            let edits = edits.map(Vec::as_slice).unwrap_or_default();
            replace_texts(input, path_field, edits)
        }
        InputShape::WrittenText {
            path_field,
            text_field,
        } => write_text(input, path_field, text_field),
    }
}

fn replace_texts(
    input: &Value,
    path_field: &str,
    replacements: &[Value],
) -> Vec<FileChange> {
    let Some(path) = read_text_field(input, path_field) else {
        return Vec::new();
    };

    let mut changes = Vec::new();
    for replacement in replacements {
        let old_text = read_text_field(replacement, OLD_TEXT_FIELD);
        let new_text = read_text_field(replacement, NEW_TEXT_FIELD);
        changes.push(FileChange {
            path: path.to_owned(),
            old_text: old_text.unwrap_or_default().to_owned(),
            new_text: new_text.unwrap_or_default().to_owned(),
        });
    }
    changes
}

fn write_text(
    input: &Value,
    path_field: &str,
    text_field: &str,
) -> Vec<FileChange> {
    let Some(path) = read_text_field(input, path_field) else {
        return Vec::new();
    };

    let new_text = read_text_field(input, text_field).unwrap_or_default();
    vec![FileChange {
        path: path.to_owned(),
        old_text: String::new(),
        new_text: new_text.to_owned(),
    }]
}
