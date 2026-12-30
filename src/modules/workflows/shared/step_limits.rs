use serde::{Deserialize, Serialize};

use super::workflow::{StepKind, WorkflowAgent};
use super::workflow_graph::WorkflowProblem;

const SECONDS_IN_A_MINUTE: u32 = 60;
const SECONDS_IN_AN_HOUR: u32 = 3600;
const HOST_LABEL_SEPARATOR: char = '.';
const HOST_LABEL_CONNECTOR: char = '-';

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct StepLimits {
    #[serde(default)]
    pub time_limit_seconds: Option<u32>,
    #[serde(default)]
    pub allowed_hosts: Vec<String>,
}

#[must_use]
pub fn describe_time_limit(seconds: u32) -> String {
    if seconds.is_multiple_of(SECONDS_IN_AN_HOUR) {
        return format!("{}h", seconds / SECONDS_IN_AN_HOUR);
    }
    if seconds.is_multiple_of(SECONDS_IN_A_MINUTE) {
        return format!("{}m", seconds / SECONDS_IN_A_MINUTE);
    }
    format!("{seconds}s")
}

pub(crate) fn validate_step_limits(
    steps: &[WorkflowAgent],
) -> Result<(), WorkflowProblem> {
    for step in steps {
        validate_limits_of_step(step)?;
    }
    Ok(())
}

fn validate_limits_of_step(
    step: &WorkflowAgent,
) -> Result<(), WorkflowProblem> {
    let limits = &step.limits;
    let step_name = step.name.clone();
    let is_limited = *limits != StepLimits::default();
    if is_limited && step.step_kind == StepKind::Person {
        return Err(WorkflowProblem::LimitsWithoutAgent { step_name });
    }
    if limits.time_limit_seconds == Some(0) {
        return Err(WorkflowProblem::EmptyTimeLimit { step_name });
    }
    for host in &limits.allowed_hosts {
        if !is_host_name(host) {
            let host = host.clone();
            return Err(WorkflowProblem::InvalidHost { step_name, host });
        }
    }
    Ok(())
}

fn is_host_name(host: &str) -> bool {
    host.split(HOST_LABEL_SEPARATOR).all(is_host_label)
}

fn is_host_label(label: &str) -> bool {
    let has_connector_at_an_end = label.starts_with(HOST_LABEL_CONNECTOR)
        || label.ends_with(HOST_LABEL_CONNECTOR);
    let has_only_host_characters = label.chars().all(|character| {
        character.is_ascii_lowercase()
            || character.is_ascii_digit()
            || character == HOST_LABEL_CONNECTOR
    });
    !label.is_empty() && !has_connector_at_an_end && has_only_host_characters
}
