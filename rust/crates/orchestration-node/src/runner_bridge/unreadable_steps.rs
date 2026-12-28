use orchestration_api::work::{RunAssignment, RunEvent, RunEventsRequest};
use orchestration_core::run::{RunFailure, StepStatus};

use crate::node_error::NodeError;

const RETRY_RUNS_ON_SAME_RUNNER: bool = false;

pub(super) fn describe_unreadable_step(
    assignment: &RunAssignment,
    problem: &NodeError,
) -> RunEventsRequest {
    let step_name = assignment.step_name.clone();
    let failure = RunFailure {
        step_name: step_name.clone(),
        runner: None,
        reason: problem.to_string(),
        retry_runs_on_same_runner: RETRY_RUNS_ON_SAME_RUNNER,
    };
    RunEventsRequest {
        batch_id: None,
        events: vec![
            RunEvent::StepStatusChanged {
                step_name,
                status: StepStatus::Failed,
            },
            RunEvent::Failed { failure },
        ],
    }
}
