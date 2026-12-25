use orchestration_core::run::LogLine;
use orchestration_core::tool_activity::{
    FileChange, FileDiff, ToolCall, ToolOutput,
};

use crate::node_error::NodeError;

pub(super) type TextConversion<'conversion> =
    dyn Fn(&str) -> Result<String, NodeError> + 'conversion;

pub(super) fn convert_log_line_texts(
    line: &LogLine,
    convert_text: &TextConversion,
) -> Result<LogLine, NodeError> {
    let tool_call = match &line.tool_call {
        Some(call) => Some(convert_tool_call_texts(call, convert_text)?),
        None => None,
    };
    let tool_output = match &line.tool_output {
        Some(output) => Some(convert_tool_output_texts(output, convert_text)?),
        None => None,
    };

    Ok(LogLine {
        text: convert_text(&line.text)?,
        tool_call,
        tool_output,
        ..line.clone()
    })
}

pub(super) fn convert_texts(
    texts: &[String],
    convert_text: &TextConversion,
) -> Result<Vec<String>, NodeError> {
    let mut converted_texts = Vec::new();
    for text in texts {
        converted_texts.push(convert_text(text)?);
    }
    Ok(converted_texts)
}

fn convert_tool_call_texts(
    call: &ToolCall,
    convert_text: &TextConversion,
) -> Result<ToolCall, NodeError> {
    let mut file_changes = Vec::new();
    for change in &call.file_changes {
        file_changes.push(FileChange {
            path: convert_text(&change.path)?,
            old_text: convert_text(&change.old_text)?,
            new_text: convert_text(&change.new_text)?,
        });
    }

    Ok(ToolCall {
        call_id: convert_text(&call.call_id)?,
        tool: convert_text(&call.tool)?,
        input: convert_text(&call.input)?,
        file_changes,
    })
}

fn convert_tool_output_texts(
    output: &ToolOutput,
    convert_text: &TextConversion,
) -> Result<ToolOutput, NodeError> {
    let mut file_diffs = Vec::new();
    for file_diff in &output.file_diffs {
        file_diffs.push(FileDiff {
            path: convert_text(&file_diff.path)?,
            kind: file_diff.kind,
            patch: convert_text(&file_diff.patch)?,
        });
    }

    Ok(ToolOutput {
        call_id: convert_text(&output.call_id)?,
        text: convert_text(&output.text)?,
        file_diffs,
    })
}
