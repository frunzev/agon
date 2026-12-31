use crate::tasks::shared::{RunEvent, StepStatus};

const EVENT_TEXT_SEPARATOR: &str = "; ";

pub fn describe_events(events: &[RunEvent], run_label: &str) -> String {
    let mut texts: Vec<String> = Vec::new();
    for text in events
        .iter()
        .filter_map(|event| describe_event(event, run_label))
    {
        if !texts.contains(&text) {
            texts.push(text);
        }
    }
    if texts.is_empty() {
        return format!("Updated {run_label}");
    }
    texts.join(EVENT_TEXT_SEPARATOR)
}

fn describe_event(event: &RunEvent, run_label: &str) -> Option<String> {
    match event {
        RunEvent::StepStatusChanged { step_name, status } => {
            Some(describe_step_change(step_name, *status, run_label))
        }
        RunEvent::QuestionAsked { step_name, .. } => {
            let status = StepStatus::WaitingForPerson;
            Some(describe_step_change(step_name, status, run_label))
        }
        RunEvent::Failed { failure } => {
            Some(format!("Failed step {} in {run_label}", failure.step_name))
        }
        RunEvent::Finished => Some(format!("Finished {run_label}")),
        RunEvent::LogAppended { .. }
        | RunEvent::StepResultRecorded { .. }
        | RunEvent::ChatAppended { .. }
        | RunEvent::SessionStarted { .. }
        | RunEvent::MessagesRead { .. }
        | RunEvent::SlashCommandsListed { .. }
        | RunEvent::WorktreeCreated { .. }
        | RunEvent::LinkChanged { .. }
        | RunEvent::UnfinishedWorkSaved { .. } => None,
    }
}

fn describe_step_change(
    step_name: &str,
    status: StepStatus,
    run_label: &str,
) -> String {
    let verb = describe_step_status(status);
    format!("{verb} step {step_name} in {run_label}")
}

fn describe_step_status(status: StepStatus) -> &'static str {
    match status {
        StepStatus::Waiting => "Queued",
        StepStatus::Running => "Started",
        StepStatus::WaitingForApproval => "Paused for approval",
        StepStatus::WaitingForPerson => "Asked a person in",
        StepStatus::Done => "Finished",
        StepStatus::Failed => "Failed",
        StepStatus::Skipped => "Skipped",
    }
}
