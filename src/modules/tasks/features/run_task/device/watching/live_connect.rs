use std::time::Duration;

use agon_shared::ids::{DeviceId, RunId};

use crate::devices::{
    Device, NodeError, PeerLink, PeerSide, open_checked_link, wait_for_answer,
};
use crate::tasks::shared::{
    ClientMessage, Run, RunnerMessage, StepStatus, decode_link_message,
    encode_link_message,
};

const LINK_ANSWER_LIMIT: Duration = Duration::from_secs(5);
const ACTIVE_STEP_STATUSES: [StepStatus; 2] =
    [StepStatus::Running, StepStatus::WaitingForApproval];
const CLOSED_BEFORE_ANSWER: &str = "the runner closed the link";
const EVENTS_BEFORE_ANSWER: &str = "the runner sent events before accepting";

pub(crate) async fn connect_to_runner(
    peer_side: &PeerSide,
    devices: &[Device],
    runner_id: &DeviceId,
    run_id: RunId,
) -> Result<PeerLink, NodeError> {
    let runner = devices
        .iter()
        .find(|device| &device.id == runner_id && !device.revoked)
        .ok_or(NodeError::NoActiveRunner)?;
    let link_point = peer_side.link_point();
    let mut link = open_checked_link(&link_point, runner).await?;
    let request = encode_link_message(&ClientMessage::Watch { run_id })?;
    link.sender.send_frame(&request).await?;

    let answer = wait_for_answer(&mut link.receiver, LINK_ANSWER_LIMIT)
        .await?
        .ok_or_else(|| NodeError::LinkRefused(CLOSED_BEFORE_ANSWER.into()))?;
    match decode_link_message::<RunnerMessage>(&answer)? {
        RunnerMessage::Accepted => Ok(link),
        RunnerMessage::Refused { reason } => {
            Err(NodeError::LinkRefused(reason))
        }
        RunnerMessage::Events { .. }
        | RunnerMessage::Answered { .. }
        | RunnerMessage::TerminalText { .. } => Err(
            NodeError::MalformedLinkMessage(EVENTS_BEFORE_ANSWER.to_owned()),
        ),
    }
}

pub(crate) fn find_active_runner(run: &Run) -> Option<&DeviceId> {
    run.steps
        .iter()
        .filter(|step| ACTIVE_STEP_STATUSES.contains(&step.status))
        .find_map(|step| step.runner.as_ref())
}
