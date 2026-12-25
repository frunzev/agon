use std::path::Path;

use orchestration_core::tool_activity::{ToolCall, ToolOutput};
use orchestration_core::workflow::AgentKind;
use orchestration_hub::agent_event::{AgentEvent, ToolAnswer, ToolUse};
use orchestration_hub::agent_log::{AgentLogLine, describe_agent_log_lines};
use orchestration_hub::agent_output::AgentOutputReader;
use orchestration_hub::workspace_mounts::CONTAINER_WORKSPACE_DIRECTORY;
use proptest::prelude::*;

use crate::json_texts::reads_as_json;

pub const FINISHED_TOOL_TEXT: &str = "the tool finished";
pub const UNKNOWN_TOOL_FAILURE: &str = "the tool failed";
pub const UNKNOWN_AGENT_ERROR: &str = "the agent reported an error";
pub const UNKNOWN_FAILURE_REASON: &str = "the agent stopped with an error";
const BLANK_TEXTS: [&str; 5] = ["", " ", "\t\n", "\u{a0}\u{3000}", "\r\n "];

pub struct LoggedCommand {
    pub lines: [String; 2],
    pub expected: [AgentLogLine; 2],
}

pub fn any_blank_text() -> impl Strategy<Value = &'static str> {
    proptest::sample::select(BLANK_TEXTS.to_vec())
}

pub fn any_tool_detail() -> impl Strategy<Value = String> {
    "[a-zA-Z0-9_.=][a-zA-Z0-9 _./=]{0,58}[a-zA-Z0-9_./=]"
}

pub fn any_relative_path() -> impl Strategy<Value = String> {
    "[a-z0-9_-]{1,12}(/[a-z0-9_-]{1,12}){0,4}/[a-z0-9_-]{1,20}\\.[a-z]{1,4}"
}

fn read_each_line(
    agent: AgentKind,
    task_folder: &Path,
    lines: &[String],
) -> Vec<Vec<AgentEvent>> {
    let mut reader = AgentOutputReader::new(agent, task_folder);
    let mut events_of_each_line = Vec::new();
    for line in lines {
        let (next_reader, agent_events) = reader.read_line(line);
        reader = next_reader;
        events_of_each_line.push(agent_events);
    }
    events_of_each_line
}

pub fn read_agent_events(
    agent: AgentKind,
    task_folder: &Path,
    lines: &[String],
) -> Vec<AgentEvent> {
    read_each_line(agent, task_folder, lines).concat()
}

pub fn read_container_events(
    agent: AgentKind,
    lines: &[String],
) -> Vec<AgentEvent> {
    let task_folder = Path::new(CONTAINER_WORKSPACE_DIRECTORY);
    read_agent_events(agent, task_folder, lines)
}

pub fn describe_agent_log(
    agent: AgentKind,
    task_folder: &Path,
    lines: &[String],
) -> Vec<AgentLogLine> {
    let events_of_each_line = read_each_line(agent, task_folder, lines);
    let mut log_lines = Vec::new();
    for (line, agent_events) in lines.iter().zip(&events_of_each_line) {
        log_lines.extend(describe_agent_log_lines(line, agent_events));
    }
    log_lines
}

pub fn describe_container_log(
    agent: AgentKind,
    lines: &[String],
) -> Vec<AgentLogLine> {
    let task_folder = Path::new(CONTAINER_WORKSPACE_DIRECTORY);
    describe_agent_log(agent, task_folder, lines)
}

pub fn expect_command_log(
    agent: AgentKind,
    commands: &[String],
    log_command: fn(&str) -> LoggedCommand,
) -> Result<(), TestCaseError> {
    let mut lines = Vec::new();
    let mut expected = Vec::new();
    for command in commands {
        let logged = log_command(command);
        lines.extend(logged.lines);
        expected.extend(logged.expected);
    }

    let log_lines = describe_container_log(agent, &lines);

    prop_assert_eq!(strip_log_tool_details(log_lines), expected);
    Ok(())
}

pub fn shows_no_raw_line(
    log_lines: &[AgentLogLine],
    lines: &[String],
) -> bool {
    log_lines.iter().all(|log_line| {
        let text = &log_line.text;
        let repeats_a_json_line = lines
            .iter()
            .any(|line| reads_as_json(line) && text.contains(line.as_str()));
        !reads_as_json(text)
            && !repeats_a_json_line
            && !text.contains('\n')
            && !text.trim().is_empty()
    })
}

pub fn normal_line(text: &str) -> AgentLogLine {
    AgentLogLine {
        text: text.to_string(),
        is_error: false,
        tool_call: None,
        tool_output: None,
    }
}

pub fn error_line(text: &str) -> AgentLogLine {
    AgentLogLine {
        is_error: true,
        ..normal_line(text)
    }
}

pub fn used_tool(description: &str) -> AgentEvent {
    AgentEvent::UsedTool(ToolUse {
        description: description.to_string(),
        call: blank_tool_call(),
    })
}

pub fn answered_tool(
    call_id: &str,
    text: &str,
    has_failed: bool,
) -> AgentEvent {
    AgentEvent::ToolAnswered(ToolAnswer {
        output: ToolOutput {
            call_id: call_id.to_owned(),
            text: text.to_owned(),
            file_diffs: Vec::new(),
        },
        has_failed,
    })
}

fn is_quiet_answer(agent_event: &AgentEvent) -> bool {
    match agent_event {
        AgentEvent::ToolAnswered(answer) => {
            answer.output.text.is_empty() && !answer.has_failed
        }
        _ => false,
    }
}

pub fn strip_tool_calls(agent_events: Vec<AgentEvent>) -> Vec<AgentEvent> {
    let mut stripped_events = Vec::new();
    for agent_event in agent_events {
        if is_quiet_answer(&agent_event) {
            continue;
        }
        let stripped_event = match agent_event {
            AgentEvent::UsedTool(tool_use) => used_tool(&tool_use.description),
            other_event => other_event,
        };
        stripped_events.push(stripped_event);
    }
    stripped_events
}

pub fn strip_log_tool_details(
    log_lines: Vec<AgentLogLine>,
) -> Vec<AgentLogLine> {
    let mut stripped_lines = Vec::new();
    for log_line in log_lines {
        stripped_lines.push(AgentLogLine {
            tool_call: None,
            tool_output: None,
            ..log_line
        });
    }
    stripped_lines
}

fn blank_tool_call() -> ToolCall {
    ToolCall {
        call_id: String::new(),
        tool: String::new(),
        input: String::new(),
        file_changes: Vec::new(),
    }
}

pub fn expect_given_text(given_text: &str, fallback: &str) -> String {
    let text = given_text.trim();
    if text.is_empty() {
        return fallback.to_string();
    }
    text.to_string()
}
