use serde_json::Value;

use super::json_fields::{join_text_blocks, read_text_field};
use super::shown_pictures::describe_shown_pictures;
use super::tool_detail_fitting::fit_tool_output;

use crate::agents::features::run_agent::{AgentEvent, ToolAnswer};
use crate::agents::shared::ToolOutput;

const CONTENT_FIELD: &str = "content";
const TYPE_FIELD: &str = "type";
const IS_ERROR_FIELD: &str = "is_error";
const TOOL_USE_ID_FIELD: &str = "tool_use_id";
const TOOL_RESULT_TYPE: &str = "tool_result";

pub(crate) fn describe_tool_results(
    message: &Value,
    task_folder: &str,
) -> Vec<AgentEvent> {
    let content = message.get(CONTENT_FIELD).and_then(Value::as_array);
    let Some(blocks) = content else {
        return Vec::new();
    };

    let mut answers = Vec::new();
    for block in blocks {
        if read_text_field(block, TYPE_FIELD) == Some(TOOL_RESULT_TYPE) {
            answers.push(describe_tool_result(block, task_folder));
            answers.extend(describe_shown_pictures(block.get(CONTENT_FIELD)));
        }
    }
    answers
}

fn describe_tool_result(block: &Value, task_folder: &str) -> AgentEvent {
    let call_id =
        read_text_field(block, TOOL_USE_ID_FIELD).unwrap_or_default();
    let read_output = ToolOutput {
        call_id: call_id.to_owned(),
        text: read_result_text(block.get(CONTENT_FIELD)),
        file_diffs: Vec::new(),
    };
    let is_error = block.get(IS_ERROR_FIELD).and_then(Value::as_bool);

    AgentEvent::ToolAnswered(ToolAnswer {
        output: fit_tool_output(read_output, task_folder),
        has_failed: is_error == Some(true),
    })
}

fn read_result_text(content: Option<&Value>) -> String {
    match content {
        Some(Value::String(text)) => text.clone(),
        Some(Value::Array(blocks)) => join_text_blocks(blocks),
        _ => String::new(),
    }
}
