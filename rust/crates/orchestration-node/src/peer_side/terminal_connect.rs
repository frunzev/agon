use std::time::Duration;

use orchestration_core::device::Device;
use orchestration_core::terminal_screen::TerminalSize;
use orchestration_p2p::peer_link::{
    PeerLink, PeerLinkReceiver, PeerLinkSender,
};
use tokio::sync::mpsc;
use tokio::time::timeout;

use super::PeerSide;
use crate::live_link_messages::{
    ClientMessage, RunnerMessage, TerminalPlace, TerminalRequest,
    decode_link_message, encode_link_message,
};
use crate::node_error::NodeError;
use crate::peer_trust::open_checked_link;
use crate::terminals::{
    TerminalChannels, TerminalFarEnd, create_terminal_channels,
};

const TERMINAL_ANSWER_LIMIT: Duration = Duration::from_secs(20);
const CLOSED_BEFORE_ANSWER: &str = "the runner closed the link";
const OTHER_ANSWER: &str = "the runner answered without a terminal";

pub(crate) async fn connect_terminal(
    peer_side: &PeerSide,
    runner: &Device,
    place: TerminalPlace,
    size: TerminalSize,
) -> Result<TerminalChannels, NodeError> {
    let opening = open_terminal_link(peer_side, runner, place, size);
    let link = timeout(TERMINAL_ANSWER_LIMIT, opening)
        .await
        .map_err(|_| NodeError::LinkTimedOut)??;
    let (near_end, far_end) = create_terminal_channels();
    tokio::spawn(relay_terminal(link, far_end));
    Ok(near_end)
}

async fn open_terminal_link(
    peer_side: &PeerSide,
    runner: &Device,
    place: TerminalPlace,
    size: TerminalSize,
) -> Result<PeerLink, NodeError> {
    let mut link = open_checked_link(&peer_side.endpoint, runner).await?;
    let opening = ClientMessage::OpenTerminal { place, size };
    link.sender
        .send_frame(&encode_link_message(&opening)?)
        .await?;

    let answer = link.receiver.receive_frame().await?;
    let answer = answer.ok_or_else(|| {
        NodeError::TerminalRefused(CLOSED_BEFORE_ANSWER.into())
    })?;
    match decode_link_message::<RunnerMessage>(&answer)? {
        RunnerMessage::Accepted => Ok(link),
        RunnerMessage::Refused { reason } => {
            Err(NodeError::TerminalRefused(reason))
        }
        _ => Err(NodeError::MalformedLinkMessage(OTHER_ANSWER.to_owned())),
    }
}

async fn relay_terminal(link: PeerLink, far_end: TerminalFarEnd) {
    let PeerLink {
        mut sender,
        mut receiver,
    } = link;
    let ending_problem = tokio::select! {
        problem = receive_texts(&mut receiver, &far_end.texts) => problem,
        problem = send_requests(&mut sender, far_end.requests) => problem,
        _closed_by_owner = far_end.closed => None,
    };
    if let Some(problem) = ending_problem {
        let _reader_is_gone = far_end.problem.send(problem);
    }
    let _link_closed = sender.close().await;
}

async fn receive_texts(
    receiver: &mut PeerLinkReceiver,
    texts: &mpsc::Sender<String>,
) -> Option<String> {
    loop {
        let frame = match receiver.receive_frame().await {
            Ok(Some(frame)) => frame,
            Ok(None) => return None,
            Err(problem) => return Some(problem.to_string()),
        };
        match decode_link_message::<RunnerMessage>(&frame) {
            Ok(RunnerMessage::TerminalText { text }) => {
                texts.send(text).await.ok()?;
            }
            Ok(RunnerMessage::Refused { reason }) => return Some(reason),
            Ok(_) => return Some(OTHER_ANSWER.to_owned()),
            Err(problem) => return Some(problem.to_string()),
        }
    }
}

async fn send_requests(
    sender: &mut PeerLinkSender,
    mut requests: mpsc::Receiver<TerminalRequest>,
) -> Option<String> {
    while let Some(request) = requests.recv().await {
        if let Err(problem) = send_request(sender, request).await {
            return Some(problem);
        }
    }
    None
}

async fn send_request(
    sender: &mut PeerLinkSender,
    request: TerminalRequest,
) -> Result<(), String> {
    let message = ClientMessage::Terminal { request };
    let frame = encode_link_message(&message)
        .map_err(|problem| problem.to_string())?;
    let sent = sender.send_frame(&frame).await;
    sent.map_err(|problem| problem.to_string())
}
