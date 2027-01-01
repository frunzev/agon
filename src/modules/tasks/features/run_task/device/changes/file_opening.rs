use super::task_files::{TaskFile, TaskFiles};
use crate::agents::{AgentEvent, ToolCall, ToolUse};
use crate::tasks::features::run_task::RunnerServer;

pub const OPEN_FILE_TOOL: &str = "open_file";
pub const OPEN_PAGE_TOOL: &str = "open_page";
const OPEN_FILE_LABEL: &str = "open file:";
const OPEN_PAGE_LABEL: &str = "open page:";
const PATH_DECORATIONS: [char; 4] = ['`', '"', '\'', '*'];
const LINE_BREAK: &str = "\n";
const OUTSIDE_PROJECT: &str = "the file is outside the project";
const NO_SUCH_FILE: &str = "the project has no such file";
const BROWSER_STAYS_CLOSED: &str = "with the sandbox on, no page of an agent \
    opens in the browser of this computer";
const NO_WEB_PAGE: &str = "it is not a web page";
const OPEN_FILE_REQUEST: &str = "## Opening a file for the person\nWhen the \
    person asks you to open or show a file, find it and add one line \
    OPEN FILE: <path> to your answer, where <path> is its path from your \
    working folder. The file then opens beside the chat. You can open only \
    files inside the folders of the repositories. When the person asks for \
    any other file, do not read it, and say that the file is outside the \
    project.";
const OPEN_PAGE_REQUEST: &str = "## Opening a page in the browser\nWhen the person asks you \
    to open a page in the browser, in Chrome or in another browser, add one \
    line OPEN PAGE: <path> to your answer, where <path> is the path of an \
    .html file inside the folders of the repositories. The page then opens \
    in the browser of this computer. Do not start a browser with a command: \
    that does not work here.";
const NO_PAGE_REQUEST: &str = "## Pages in the browser\nYou work in a \
    sandbox, so you cannot open a page in the browser of the person. When \
    the person asks for that, say so and show the file beside the chat \
    instead.";

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OpenRequest {
    File(String),
    Page(String),
}

#[must_use]
pub fn compose_open_request(is_in_sandbox: bool) -> String {
    let page_request = if is_in_sandbox {
        NO_PAGE_REQUEST
    } else {
        OPEN_PAGE_REQUEST
    };
    format!("{OPEN_FILE_REQUEST}\n\n{page_request}")
}

pub async fn open_requested_files<S: RunnerServer>(
    server: &S,
    task_files: &TaskFiles,
    agent_events: Vec<AgentEvent>,
) -> Vec<AgentEvent> {
    let mut completed_events = Vec::new();
    for agent_event in agent_events {
        let AgentEvent::Said(text) = &agent_event else {
            completed_events.push(agent_event);
            continue;
        };
        let (speech, requests) = split_open_requests(text);
        for request in requests {
            let opened = match &request {
                OpenRequest::File(path) => open_file(task_files, path).await,
                OpenRequest::Page(path) => {
                    open_page(server, task_files, path).await
                }
            };
            completed_events.push(opened);
        }
        if !speech.is_empty() {
            completed_events.push(AgentEvent::Said(speech));
        }
    }
    completed_events
}

#[must_use]
pub fn split_open_requests(text: &str) -> (String, Vec<OpenRequest>) {
    let mut spoken_lines = Vec::new();
    let mut requests = Vec::new();
    for line in text.lines() {
        match read_open_request(line) {
            Some(request) => requests.push(request),
            None => spoken_lines.push(line),
        }
    }
    let speech = spoken_lines.join(LINE_BREAK).trim().to_owned();
    (speech, requests)
}

fn read_open_request(line: &str) -> Option<OpenRequest> {
    let line = line.trim().trim_matches(PATH_DECORATIONS);
    let file = read_path_after(line, OPEN_FILE_LABEL).map(OpenRequest::File);
    file.or_else(|| {
        read_path_after(line, OPEN_PAGE_LABEL).map(OpenRequest::Page)
    })
}

fn read_path_after(line: &str, wanted_label: &str) -> Option<String> {
    let label = line.get(..wanted_label.len())?;
    if !label.eq_ignore_ascii_case(wanted_label) {
        return None;
    }
    let path = line[wanted_label.len()..].trim();
    let path = path.trim_matches(PATH_DECORATIONS).trim();
    (!path.is_empty()).then(|| path.to_owned())
}

async fn open_file(task_files: &TaskFiles, path: &str) -> AgentEvent {
    match find_project_file(task_files, path).await {
        Ok(file) => {
            let description = format!("Opened {}", file.shown_path);
            tell_opened(description, OPEN_FILE_TOOL, file)
        }
        Err(reason) => refuse_to_open(path, reason),
    }
}

async fn open_page<S: RunnerServer>(
    server: &S,
    task_files: &TaskFiles,
    path: &str,
) -> AgentEvent {
    if task_files.is_in_sandbox() {
        return refuse_to_open(path, BROWSER_STAYS_CLOSED);
    }
    let file = match find_project_file(task_files, path).await {
        Ok(file) => file,
        Err(reason) => return refuse_to_open(path, reason),
    };
    let Some(page) = file.locate_web_page() else {
        return refuse_to_open(path, NO_WEB_PAGE);
    };
    if let Err(problem) = server.open_page(&page).await {
        return refuse_to_open(path, &problem.reason);
    }
    let description = format!("Opened {} in the browser", file.shown_path);
    tell_opened(description, OPEN_PAGE_TOOL, file)
}

async fn find_project_file(
    task_files: &TaskFiles,
    path: &str,
) -> Result<TaskFile, &'static str> {
    let file = task_files.locate(path).ok_or(OUTSIDE_PROJECT)?;
    task_files.bring_back(std::slice::from_ref(&file)).await;
    if file.is_missing() {
        return Err(NO_SUCH_FILE);
    }
    if !file.is_stored_in_worktree() {
        return Err(OUTSIDE_PROJECT);
    }
    Ok(file)
}

fn refuse_to_open(path: &str, reason: &str) -> AgentEvent {
    AgentEvent::Said(format!("I cannot open {path}: {reason}."))
}

fn tell_opened(description: String, tool: &str, file: TaskFile) -> AgentEvent {
    AgentEvent::UsedTool(ToolUse {
        description,
        call: ToolCall {
            call_id: String::new(),
            tool: tool.to_owned(),
            input: file.shown_path,
            file_changes: Vec::new(),
        },
    })
}
