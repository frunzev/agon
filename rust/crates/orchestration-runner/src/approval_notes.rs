use std::fmt::Display;

use chrono::{DateTime, Utc};
use orchestration_api::work::RunEvent;
use orchestration_core::approval::ApprovalPolicy;
use orchestration_core::local_folders::parse_local_address;
use orchestration_core::run::{LogLine, StepStatus};

const AUTOMATIC_TOOLS_NOTE: &str =
    "Tool permissions: Auto, the agent uses its tools without asking";
const AUTOMATIC_SUFFIX: &str = " (auto)";
const ONE_COMMIT: &str = "1 commit";

#[must_use]
pub fn describe_push(
    commit_count: usize,
    branch: &str,
    repository_address: &str,
) -> String {
    let commits = count_commits(commit_count);
    let place = describe_push_place(repository_address);
    format!("Pushed {commits} to {branch} in {place}")
}

#[must_use]
pub fn describe_left_commits(
    commit_count: usize,
    branch: &str,
    repository_address: &str,
) -> String {
    let commits = count_commits(commit_count);
    let place = describe_push_place(repository_address);
    format!("Left for the next push: {commits} on {branch} in {place}")
}

fn count_commits(commit_count: usize) -> String {
    if commit_count == 1 {
        return ONE_COMMIT.to_owned();
    }
    format!("{commit_count} commits")
}

#[must_use]
pub fn describe_denied_push(branch: &str, repository_address: &str) -> String {
    let place = describe_push_place(repository_address);
    format!(
        "You denied the push to {branch} in {place}, so nothing was pushed."
    )
}

pub(crate) fn describe_push_place(repository_address: &str) -> String {
    match parse_local_address(repository_address) {
        Ok(folder) => folder.name().to_owned(),
        Err(_) => repository_address.to_owned(),
    }
}

pub(crate) fn shorten_reason(problem: &impl Display) -> String {
    let reason = problem.to_string();
    reason.lines().next().unwrap_or_default().to_owned()
}

#[must_use]
pub fn describe_automatic_push(
    commit_count: usize,
    branch: &str,
    repository_address: &str,
) -> String {
    let push = describe_push(commit_count, branch, repository_address);
    format!("{push}{AUTOMATIC_SUFFIX}")
}

#[must_use]
pub fn describe_step_start(
    step_name: &str,
    approval_policy: ApprovalPolicy,
    at: DateTime<Utc>,
) -> Vec<RunEvent> {
    let mut events = vec![RunEvent::StepStatusChanged {
        step_name: step_name.to_owned(),
        status: StepStatus::Running,
    }];
    if approval_policy == ApprovalPolicy::NeverAsk {
        events.push(note_in_log(step_name, AUTOMATIC_TOOLS_NOTE, at));
    }
    events
}

#[must_use]
pub fn note_in_log(
    step_name: &str,
    text: &str,
    at: DateTime<Utc>,
) -> RunEvent {
    RunEvent::LogAppended {
        line: LogLine {
            at,
            step_name: step_name.to_owned(),
            text: text.to_owned(),
            is_error: false,
            tool_call: None,
            tool_output: None,
        },
    }
}
