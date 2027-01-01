use super::confirmed_messages::leave_out_unconfirmed;
use super::signed_work::check_signed_work;
use crate::devices::{Device, DeviceSession, Node, NodeError};
use crate::tasks::shared::{
    Run, RunAssignment, RunEvent, RunEventsRequest, RunFailure, StepStatus,
    is_message_for, open_run_assignment,
};

const RETRY_RUNS_ON_SAME_RUNNER: bool = false;

pub(super) async fn open_or_report(
    node: &Node,
    sealed: &RunAssignment,
) -> Result<RunAssignment, NodeError> {
    let session = node.open_session()?;
    let devices = session.list_devices().await?;
    if let Ok(assignment) = open_work(node, &session, &devices, sealed) {
        return Ok(assignment);
    }
    node.renew_account().await?;

    let session = node.open_session()?;
    let devices = session.list_devices().await?;
    let opening = open_work(node, &session, &devices, sealed);
    if let Err(problem) = &opening {
        let report = describe_unreadable_step(sealed, problem);
        session
            .client()
            .send_run_events(sealed.run.id, &report)
            .await?;
    }
    opening
}

fn open_work(
    node: &Node,
    session: &DeviceSession,
    devices: &[Device],
    sealed: &RunAssignment,
) -> Result<RunAssignment, NodeError> {
    let signed_work = check_signed_work(sealed, devices)?;
    let mut assignment = open_run_assignment(&session.keyring, sealed)?;
    leave_out_unconfirmed(
        &mut assignment.run.chat,
        &sealed.run,
        devices,
        sealed.workspace_id,
    );
    let Run { chat, steps, .. } = &mut assignment.run;
    let step_name = &assignment.step_name;
    chat.retain(|message| is_message_for(message, step_name, steps));
    node.device_files().admit_signed_work(&signed_work)?;
    Ok(assignment)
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
