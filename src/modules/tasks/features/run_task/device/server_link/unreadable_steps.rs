use crate::devices::{Node, NodeError};
use crate::tasks::shared::{
    RunAssignment, RunEvent, RunEventsRequest, RunFailure, StepStatus,
    open_run_assignment,
};

const RETRY_RUNS_ON_SAME_RUNNER: bool = false;

pub(super) async fn open_or_report(
    node: &Node,
    sealed: &RunAssignment,
) -> Result<RunAssignment, NodeError> {
    let session = node.open_session()?;
    if let Ok(assignment) = open_run_assignment(&session.keyring, sealed) {
        return Ok(assignment);
    }
    node.renew_account().await?;

    let session = node.open_session()?;
    let opening = open_run_assignment(&session.keyring, sealed);
    if let Err(problem) = &opening {
        let report = describe_unreadable_step(sealed, problem);
        session
            .client()
            .send_run_events(sealed.run.id, &report)
            .await?;
    }
    opening
}

fn describe_unreadable_step(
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
