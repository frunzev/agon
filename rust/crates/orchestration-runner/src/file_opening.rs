use orchestration_core::tool_activity::ToolCall;
use orchestration_hub::agent_event::{AgentEvent, ToolUse};

use crate::task_files::TaskFiles;

pub const OPEN_FILE_TOOL: &str = "open_file";
const OPEN_FILE_LABEL: &str = "open file:";
const PATH_DECORATIONS: [char; 4] = ['`', '"', '\'', '*'];
const LINE_BREAK: &str = "\n";
const OPEN_FILE_REQUEST: &str = "## Opening a file for the person\nWhen the \
    person asks you to open or show a file, find it and add one line \
    OPEN FILE: <path> to your answer, where <path> is its path from your \
    working folder. The file then opens beside the chat. You can open only \
    files inside the folders of the repositories. When the person asks for \
    any other file, do not read it, and say that the file is outside the \
    project.";

#[must_use]
pub fn compose_open_file_request() -> String {
    OPEN_FILE_REQUEST.to_owned()
}

pub(crate) fn open_requested_files(
    task_files: &TaskFiles,
    agent_events: Vec<AgentEvent>,
) -> Vec<AgentEvent> {
    let mut completed_events = Vec::new();
    for agent_event in agent_events {
        let AgentEvent::Said(text) = &agent_event else {
            completed_events.push(agent_event);
            continue;
        };
        let (speech, requested_paths) = split_open_requests(text);
        for path in requested_paths {
            completed_events.push(open_file(task_files, &path));
        }
        if !speech.is_empty() {
            completed_events.push(AgentEvent::Said(speech));
        }
    }
    completed_events
}

#[must_use]
pub fn split_open_requests(text: &str) -> (String, Vec<String>) {
    let mut spoken_lines = Vec::new();
    let mut requested_paths = Vec::new();
    for line in text.lines() {
        match read_requested_path(line) {
            Some(path) => requested_paths.push(path),
            None => spoken_lines.push(line),
        }
    }
    let speech = spoken_lines.join(LINE_BREAK).trim().to_owned();
    (speech, requested_paths)
}

fn read_requested_path(line: &str) -> Option<String> {
    let line = line.trim().trim_matches(PATH_DECORATIONS);
    let label = line.get(..OPEN_FILE_LABEL.len())?;
    if !label.eq_ignore_ascii_case(OPEN_FILE_LABEL) {
        return None;
    }
    let path = line[OPEN_FILE_LABEL.len()..].trim();
    let path = path.trim_matches(PATH_DECORATIONS).trim();
    (!path.is_empty()).then(|| path.to_owned())
}

fn open_file(task_files: &TaskFiles, path: &str) -> AgentEvent {
    let Some(file) = task_files.locate(path) else {
        let refusal =
            format!("I cannot open {path}: the file is outside the project.");
        return AgentEvent::Said(refusal);
    };
    if file.is_missing() {
        let refusal =
            format!("I cannot open {path}: the project has no such file.");
        return AgentEvent::Said(refusal);
    }
    if !file.is_stored_in_worktree() {
        let refusal =
            format!("I cannot open {path}: the file is outside the project.");
        return AgentEvent::Said(refusal);
    }
    AgentEvent::UsedTool(ToolUse {
        description: format!("Opened {}", file.shown_path),
        call: ToolCall {
            call_id: String::new(),
            tool: OPEN_FILE_TOOL.to_owned(),
            input: file.shown_path,
            file_changes: Vec::new(),
        },
    })
}
