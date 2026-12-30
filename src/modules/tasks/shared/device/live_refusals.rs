use super::live_link_messages::{RunnerMessage, encode_link_message};
use crate::devices::{NodeError, PeerLinkSender};

pub async fn refuse_unchecked(sender: PeerLinkSender, problem: &NodeError) {
    if tells_no_inner_detail(problem) {
        return refuse(sender, problem).await;
    }
    refuse(sender, &NodeError::PeerNotChecked).await;
}

fn tells_no_inner_detail(problem: &NodeError) -> bool {
    matches!(
        problem,
        NodeError::UntrustedPeer
            | NodeError::UntrustedFileReader
            | NodeError::UntrustedTerminalClient
            | NodeError::TerminalNotAllowed
            | NodeError::RepositoryOutsideProject(_)
            | NodeError::NotFound { .. }
            | NodeError::LinkClosedBeforeRequest
            | NodeError::LinkRequestTimedOut
            | NodeError::MalformedLinkMessage(_)
    )
}

pub async fn refuse(sender: PeerLinkSender, problem: &NodeError) {
    let refusal = RunnerMessage::Refused {
        reason: problem.to_string(),
    };
    finish_with(sender, &refusal).await;
}

pub async fn finish_with(mut sender: PeerLinkSender, message: &RunnerMessage) {
    let _message_sent = send_message(&mut sender, message).await;
    let _link_closed = sender.close().await;
}

pub async fn send_message(
    sender: &mut PeerLinkSender,
    message: &RunnerMessage,
) -> Result<(), NodeError> {
    let frame = encode_link_message(message)?;
    sender.send_frame(&frame).await?;
    Ok(())
}
