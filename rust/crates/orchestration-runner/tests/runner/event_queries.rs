use orchestration_api::work::{RepositoryPatch, RunEvent};
use orchestration_core::run::{
    AgentQuestion, ChatMessage, LogLine, RunFailure, StepStatus,
};

pub fn step_statuses(events: &[RunEvent]) -> Vec<(String, StepStatus)> {
    let mut statuses = Vec::new();
    for event in events {
        if let RunEvent::StepStatusChanged { step_name, status } = event {
            statuses.push((step_name.clone(), *status));
        }
    }
    statuses
}

pub fn log_lines(events: &[RunEvent]) -> Vec<LogLine> {
    let mut lines = Vec::new();
    for event in events {
        if let RunEvent::LogAppended { line } = event {
            lines.push(line.clone());
        }
    }
    lines
}

pub fn log_texts(events: &[RunEvent]) -> Vec<String> {
    let mut texts = Vec::new();
    for line in log_lines(events) {
        texts.push(line.text);
    }
    texts
}

pub fn has_logged(events: &[RunEvent], text: &str) -> bool {
    log_texts(events).iter().any(|logged| logged.contains(text))
}

pub fn asked_questions(events: &[RunEvent]) -> Vec<AgentQuestion> {
    let mut questions = Vec::new();
    for event in events {
        if let RunEvent::QuestionAsked { question, .. } = event {
            questions.push(question.clone());
        }
    }
    questions
}

pub fn chat_messages(events: &[RunEvent]) -> Vec<ChatMessage> {
    let mut messages = Vec::new();
    for event in events {
        if let RunEvent::ChatAppended { message } = event {
            messages.push(message.clone());
        }
    }
    messages
}

pub fn chat_texts(events: &[RunEvent]) -> Vec<String> {
    let mut texts = Vec::new();
    for message in chat_messages(events) {
        texts.push(message.text);
    }
    texts
}

pub fn sessions(events: &[RunEvent]) -> Vec<String> {
    let mut started_sessions = Vec::new();
    for event in events {
        if let RunEvent::SessionStarted { session, .. } = event {
            started_sessions.push(session.clone());
        }
    }
    started_sessions
}

pub fn branches(events: &[RunEvent]) -> Vec<String> {
    let mut created_branches = Vec::new();
    for event in events {
        if let RunEvent::WorktreeCreated { branch } = event {
            created_branches.push(branch.clone());
        }
    }
    created_branches
}

pub fn failures(events: &[RunEvent]) -> Vec<RunFailure> {
    let mut reported_failures = Vec::new();
    for event in events {
        if let RunEvent::Failed { failure } = event {
            reported_failures.push(failure.clone());
        }
    }
    reported_failures
}

pub fn failure_reasons(events: &[RunEvent]) -> Vec<String> {
    let mut reasons = Vec::new();
    for failure in failures(events) {
        reasons.push(failure.reason);
    }
    reasons
}

pub fn step_results(events: &[RunEvent]) -> Vec<(String, String)> {
    let mut results = Vec::new();
    for event in events {
        if let RunEvent::StepResultRecorded {
            step_name, result, ..
        } = event
        {
            results.push((step_name.clone(), result.clone()));
        }
    }
    results
}

pub fn unfinished_work_saves(
    events: &[RunEvent],
) -> Vec<(String, Vec<RepositoryPatch>)> {
    let mut saves = Vec::new();
    for event in events {
        if let RunEvent::UnfinishedWorkSaved { step_name, changes } = event {
            saves.push((step_name.clone(), changes.clone()));
        }
    }
    saves
}

pub fn count_read_messages(events: &[RunEvent]) -> Vec<usize> {
    let mut counts = Vec::new();
    for event in events {
        if let RunEvent::MessagesRead {
            count,
            step_name: Some(_),
        } = event
        {
            counts.push(*count);
        }
    }
    counts
}

pub fn talking_steps(events: &[RunEvent]) -> Vec<&str> {
    let mut step_names = Vec::new();
    for event in events {
        if let RunEvent::SessionStarted { step_name, .. }
        | RunEvent::MessagesRead { step_name, .. } = event
        {
            step_names.extend(step_name.as_deref());
        }
    }
    step_names
}

pub fn has_status(events: &[RunEvent], wanted: StepStatus) -> bool {
    let statuses = step_statuses(events);
    statuses
        .iter()
        .any(|(_step_name, status)| *status == wanted)
}
