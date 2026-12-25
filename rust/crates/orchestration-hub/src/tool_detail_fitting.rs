use orchestration_core::tool_activity::{FileChange, ToolCall, ToolOutput};

use crate::task_folder_paths::{
    relate_path_to_task_folder, relate_to_task_folder,
};
use crate::text_shortening::shorten_within_characters;

const MAXIMUM_TOOL_INPUT_CHARACTERS: usize = 16_000;
const MAXIMUM_FILE_TEXT_CHARACTERS: usize = 16_000;
const MAXIMUM_TOOL_OUTPUT_CHARACTERS: usize = 4_000;

pub(crate) fn fit_tool_call(
    read_call: ToolCall,
    task_folder: &str,
) -> ToolCall {
    let related_input = relate_to_task_folder(&read_call.input, task_folder);
    let mut fitted_changes = Vec::new();
    for change in &read_call.file_changes {
        fitted_changes.push(fit_file_change(change, task_folder));
    }

    ToolCall {
        input: shorten_within_characters(
            &related_input,
            MAXIMUM_TOOL_INPUT_CHARACTERS,
        ),
        file_changes: fitted_changes,
        ..read_call
    }
}

pub(crate) fn fit_tool_output(
    read_output: ToolOutput,
    task_folder: &str,
) -> ToolOutput {
    let related_text = relate_to_task_folder(&read_output.text, task_folder);
    ToolOutput {
        text: shorten_within_characters(
            &related_text,
            MAXIMUM_TOOL_OUTPUT_CHARACTERS,
        ),
        ..read_output
    }
}

fn fit_file_change(read_change: &FileChange, task_folder: &str) -> FileChange {
    FileChange {
        path: relate_path_to_task_folder(&read_change.path, task_folder),
        old_text: shorten_within_characters(
            &read_change.old_text,
            MAXIMUM_FILE_TEXT_CHARACTERS,
        ),
        new_text: shorten_within_characters(
            &read_change.new_text,
            MAXIMUM_FILE_TEXT_CHARACTERS,
        ),
    }
}
