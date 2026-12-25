use serde::Deserialize;
use serde_json::Value;

use orchestration_core::tool_activity::ToolOutput;

use crate::agent_event::{AgentEvent, ToolAnswer};
use crate::failure_texts::{
    UNKNOWN_AGENT_ERROR, UNKNOWN_FAILURE_REASON, choose_given_text,
};
use crate::json_lines::describe_unread_line;
use crate::json_terminal_codes::strip_terminal_codes_in_json;
use crate::known_tools::{GEMINI_SHAPED_TOOLS, GEMINI_TOOLS};
use crate::tool_detail_fitting::fit_tool_output;
use crate::tool_inputs::GivenToolCall;
use crate::tool_uses::use_tool;

const ASSISTANT_ROLE: &str = "assistant";
const SUCCESS_STATUS: &str = "success";
const ERROR_STATUS: &str = "error";

pub(crate) enum GeminiLine {
    SpeechPart(String),
    EndsSpeech(Vec<AgentEvent>),
    KeepsSpeech,
}

#[derive(Debug, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
enum GeminiEvent {
    Init {
        #[serde(default)]
        session_id: String,
    },
    Message {
        #[serde(default)]
        role: String,
        #[serde(default)]
        content: String,
    },
    ToolUse {
        #[serde(default)]
        tool_name: String,
        #[serde(default)]
        tool_id: String,
        #[serde(default)]
        parameters: Value,
    },
    ToolResult {
        #[serde(default)]
        tool_id: String,
        #[serde(default)]
        status: String,
        #[serde(default)]
        output: String,
        #[serde(default)]
        error: GeminiError,
    },
    Error {
        #[serde(default)]
        message: String,
    },
    Result {
        #[serde(default)]
        status: String,
        #[serde(default)]
        error: GeminiError,
    },
    #[serde(other)]
    Other,
}

#[derive(Debug, Default, Deserialize)]
struct GeminiError {
    #[serde(default)]
    message: String,
    #[serde(default, rename = "type")]
    error_type: String,
}

pub(crate) fn parse_gemini_line(line: &str, task_folder: &str) -> GeminiLine {
    if let Some(speech_part) = read_speech_part(line) {
        return GeminiLine::SpeechPart(speech_part);
    }
    let readable_line = strip_terminal_codes_in_json(line);
    let Ok(event) = serde_json::from_str::<GeminiEvent>(&readable_line) else {
        return read_unread_line(&readable_line);
    };

    match event {
        GeminiEvent::Init { session_id } => {
            GeminiLine::EndsSpeech(start_session(session_id))
        }
        GeminiEvent::ToolUse {
            tool_name,
            tool_id,
            parameters,
        } => {
            let given_call = GivenToolCall {
                call_id: &tool_id,
                tool_name: &tool_name,
                input: &parameters,
            };
            let tool_use = use_tool(
                &GEMINI_TOOLS,
                &GEMINI_SHAPED_TOOLS,
                &given_call,
                task_folder,
            );
            GeminiLine::EndsSpeech(vec![tool_use])
        }
        GeminiEvent::ToolResult {
            tool_id,
            status,
            output,
            error,
        } => {
            let read_output = ToolOutput {
                call_id: tool_id,
                text: choose_answer_text(&status, output, error),
                file_diffs: Vec::new(),
            };
            let tool_answer = ToolAnswer {
                output: fit_tool_output(read_output, task_folder),
                has_failed: status == ERROR_STATUS,
            };
            GeminiLine::EndsSpeech(vec![AgentEvent::ToolAnswered(tool_answer)])
        }
        GeminiEvent::Error { message } => {
            let error = choose_given_text(&[&message], UNKNOWN_AGENT_ERROR);
            GeminiLine::EndsSpeech(vec![AgentEvent::ToolFailed(error)])
        }
        GeminiEvent::Result { status, error } => {
            GeminiLine::EndsSpeech(vec![describe_result(&status, &error)])
        }
        GeminiEvent::Message { .. } | GeminiEvent::Other => {
            GeminiLine::KeepsSpeech
        }
    }
}

fn read_speech_part(line: &str) -> Option<String> {
    let event = serde_json::from_str::<GeminiEvent>(line).ok()?;
    let GeminiEvent::Message { role, content } = event else {
        return None;
    };
    (role == ASSISTANT_ROLE).then_some(content)
}

fn read_unread_line(line: &str) -> GeminiLine {
    let agent_events = describe_unread_line(line);
    if agent_events.is_empty() {
        return GeminiLine::KeepsSpeech;
    }
    GeminiLine::EndsSpeech(agent_events)
}

fn start_session(session_id: String) -> Vec<AgentEvent> {
    if session_id.trim().is_empty() {
        return Vec::new();
    }
    vec![AgentEvent::SessionStarted(session_id)]
}

fn choose_answer_text(
    status: &str,
    output: String,
    error: GeminiError,
) -> String {
    let has_error_message = !error.message.trim().is_empty();
    if status == ERROR_STATUS && has_error_message {
        return error.message;
    }
    output
}

fn describe_result(status: &str, error: &GeminiError) -> AgentEvent {
    if status == SUCCESS_STATUS {
        return AgentEvent::Finished;
    }
    let given_reasons = [error.message.as_str(), error.error_type.as_str()];
    let reason = choose_given_text(&given_reasons, UNKNOWN_FAILURE_REASON);
    AgentEvent::Failed(reason)
}
