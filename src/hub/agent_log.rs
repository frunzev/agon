use orchestration_core::attached_files::write_attached_file;
use orchestration_core::secret_hiding::hide_secrets;
use orchestration_core::tool_activity::{ToolCall, ToolOutput};

use crate::agent_event::{AgentEvent, ToolAnswer, ToolUse};
use crate::failure_texts::UNKNOWN_TOOL_FAILURE;
use crate::json_lines::reads_as_json;
use crate::terminal_text::strip_terminal_control_sequences;
use crate::text_shortening::{
    shorten_to_characters, shorten_within_characters,
};

const MAXIMUM_LOG_TEXT_CHARACTERS: usize = 120;
const MAXIMUM_SAID_CHARACTERS: usize = 16_000;
const SAID_PREFIX: &str = "Said: ";
const FAILED_PREFIX: &str = "Failed: ";
const SESSION_PREFIX: &str = "Agent started, session ";
const FINISHED_TEXT: &str = "Finished";
const FINISHED_TOOL_TEXT: &str = "the tool finished";
const WORD_SEPARATOR: &str = " ";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AgentLogLine {
    pub text: String,
    pub is_error: bool,
    pub tool_call: Option<ToolCall>,
    pub tool_output: Option<ToolOutput>,
}

#[must_use]
pub fn describe_agent_log_lines(
    line: &str,
    agent_events: &[AgentEvent],
) -> Vec<AgentLogLine> {
    let visible_text = strip_terminal_control_sequences(line);
    let shown_text = hide_secrets(&visible_text);
    let printed_text = shown_text.trim_end();
    if printed_text.trim_start().is_empty() {
        return Vec::new();
    }
    if !reads_as_json(&join_words(printed_text)) {
        return describe_printed_line(printed_text, agent_events);
    }
    describe_agent_event_log_lines(agent_events)
}

#[must_use]
pub fn describe_agent_event_log_lines(
    agent_events: &[AgentEvent],
) -> Vec<AgentLogLine> {
    let mut log_lines = Vec::new();
    for agent_event in agent_events {
        if let Some(log_line) = describe_agent_event(agent_event) {
            log_lines.push(log_line);
        }
    }
    log_lines
}

fn describe_printed_line(
    printed_text: &str,
    agent_events: &[AgentEvent],
) -> Vec<AgentLogLine> {
    let printed_speech = [AgentEvent::Said(printed_text.to_string())];
    let speech_ended_by_the_line =
        agent_events.strip_suffix(&printed_speech).unwrap_or(&[]);
    let mut log_lines =
        describe_agent_event_log_lines(speech_ended_by_the_line);
    log_lines.push(normal_line(printed_text.to_string()));
    log_lines
}

fn describe_agent_event(agent_event: &AgentEvent) -> Option<AgentLogLine> {
    match agent_event {
        AgentEvent::Said(text) => {
            let said = keep_readable_speech(text)?;
            Some(normal_line(format!("{SAID_PREFIX}{said}")))
        }
        AgentEvent::AttachedFile(file) => {
            let sent = write_attached_file(file);
            Some(normal_line(format!("{SAID_PREFIX}{sent}")))
        }
        AgentEvent::UsedTool(tool_use) => Some(tool_call_line(tool_use)),
        AgentEvent::ToolAnswered(tool_answer) => {
            Some(tool_output_line(tool_answer))
        }
        AgentEvent::ToolFailed(error) => {
            shorten_readable_text(error).map(error_line)
        }
        AgentEvent::Finished => Some(normal_line(FINISHED_TEXT.to_string())),
        AgentEvent::Failed(reason) => {
            let reason = shorten_readable_text(reason)?;
            Some(error_line(format!("{FAILED_PREFIX}{reason}")))
        }
        AgentEvent::SessionStarted(session) => {
            let session = shorten_readable_text(session)?;
            Some(normal_line(format!("{SESSION_PREFIX}{session}")))
        }
        AgentEvent::ShowedPicture(_)
        | AgentEvent::ListedSlashCommands(_)
        | AgentEvent::AskedForApproval(_) => None,
    }
}

fn keep_readable_speech(text: &str) -> Option<String> {
    let visible_text = strip_terminal_control_sequences(text);
    let speech = visible_text.trim();
    if speech.is_empty() || reads_as_json(speech) {
        return None;
    }
    Some(shorten_within_characters(speech, MAXIMUM_SAID_CHARACTERS))
}

fn shorten_readable_text(text: &str) -> Option<String> {
    let visible_text = strip_terminal_control_sequences(text);
    let one_line = join_words(&visible_text);
    if one_line.is_empty() || reads_as_json(&one_line) {
        return None;
    }
    Some(shorten_to_characters(
        &one_line,
        MAXIMUM_LOG_TEXT_CHARACTERS,
    ))
}

fn join_words(text: &str) -> String {
    let words: Vec<&str> = text.split_whitespace().collect();
    words.join(WORD_SEPARATOR)
}

fn summarize_tool_output(tool_answer: &ToolAnswer) -> String {
    let readable_output = shorten_readable_text(&tool_answer.output.text);
    let fallback_text = if tool_answer.has_failed {
        UNKNOWN_TOOL_FAILURE
    } else {
        FINISHED_TOOL_TEXT
    };
    readable_output.unwrap_or_else(|| fallback_text.to_string())
}

fn tool_call_line(tool_use: &ToolUse) -> AgentLogLine {
    AgentLogLine {
        tool_call: Some(tool_use.call.clone()),
        ..normal_line(tool_use.description.clone())
    }
}

fn tool_output_line(tool_answer: &ToolAnswer) -> AgentLogLine {
    AgentLogLine {
        text: summarize_tool_output(tool_answer),
        is_error: tool_answer.has_failed,
        tool_call: None,
        tool_output: Some(tool_answer.output.clone()),
    }
}

fn normal_line(text: String) -> AgentLogLine {
    AgentLogLine {
        text,
        is_error: false,
        tool_call: None,
        tool_output: None,
    }
}

fn error_line(text: String) -> AgentLogLine {
    AgentLogLine {
        is_error: true,
        ..normal_line(text)
    }
}
