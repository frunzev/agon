use std::time::Duration;

use orchestration_core::device::Device;

use super::{PeerSide, wait_for_answer};
use crate::live_link_messages::{
    ClientMessage, FileAnswer, FileRequest, RunnerMessage,
    decode_link_message, encode_link_message,
};
use crate::node_error::NodeError;
use crate::peer_trust::open_checked_link;

const FILE_ANSWER_LIMIT: Duration = Duration::from_secs(30);
const CLOSED_BEFORE_ANSWER: &str = "the runner closed the link";
const ANSWER_WITHOUT_FILES: &str = "the runner answered without files";

pub(crate) async fn ask_runner_for_files(
    peer_side: &PeerSide,
    runner: &Device,
    request: FileRequest,
) -> Result<FileAnswer, NodeError> {
    let link_point = peer_side.link_point();
    let mut link = open_checked_link(&link_point, runner).await?;
    let frame = encode_link_message(&ClientMessage::Browse { request })?;
    link.sender.send_frame(&frame).await?;

    let answer = wait_for_answer(&mut link.receiver, FILE_ANSWER_LIMIT)
        .await?
        .ok_or_else(|| NodeError::FilesRefused(CLOSED_BEFORE_ANSWER.into()))?;
    match decode_link_message::<RunnerMessage>(&answer)? {
        RunnerMessage::Answered { answer } => Ok(answer),
        RunnerMessage::Refused { reason } => {
            Err(NodeError::FilesRefused(reason))
        }
        RunnerMessage::Accepted
        | RunnerMessage::Events { .. }
        | RunnerMessage::TerminalText { .. } => Err(
            NodeError::MalformedLinkMessage(ANSWER_WITHOUT_FILES.to_owned()),
        ),
    }
}
