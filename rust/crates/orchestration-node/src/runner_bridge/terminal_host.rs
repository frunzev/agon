use std::time::Duration;

use orchestration_core::device::Device;
use orchestration_core::peer_address::ENDPOINT_PUBLIC_KEY_LENGTH;
use orchestration_core::terminal_screen::TerminalSize;
use orchestration_hub::worktree_roots::WorktreeRoots;
use orchestration_p2p::peer_link::{PeerLinkReceiver, PeerLinkSender};
use tokio::sync::mpsc;
use tokio::time::Instant;

use super::agent_placing::find_offered_engine;
use super::live_host::{refuse, refuse_unchecked, send_message};
use super::task_shell_guard::guard_task_shell;
use super::terminal_access::{check_terminal_client, check_terminal_peer};
use super::trust_rechecking::wait_for_lost_trust;
use crate::device_files::ComputerPermission;
use crate::live_link_messages::{
    ClientMessage, RunnerMessage, TerminalPlace, TerminalRequest,
    decode_link_message,
};
use crate::node::{DeviceSession, Node};
use crate::node_error::NodeError;
use crate::terminals::{
    ShellSurroundings, TerminalChannels, check_terminal_request,
};

pub(crate) async fn open_own_shell(
    node: &Node,
    session: &DeviceSession,
    devices: &[Device],
    place: TerminalPlace,
    size: TerminalSize,
) -> Result<TerminalChannels, NodeError> {
    if node.runner_state().settings_in_effect().is_none() {
        return Err(NodeError::RunnerUnavailable);
    }
    let own_id = &session.account.device.id;
    check_terminal_client(devices, own_id, own_id)?;
    open_shell(node, place, size).await
}

pub(super) async fn serve_terminal(
    node: &Node,
    mut sender: PeerLinkSender,
    mut receiver: PeerLinkReceiver,
    place: TerminalPlace,
    size: TerminalSize,
    trust_recheck_interval: Duration,
) {
    let peer_key = sender.remote_public_key();
    let asked_at = Instant::now();
    let check_asker = || check_peer(node, &peer_key, place);
    if let Err(problem) = check_asker().await {
        return refuse_unchecked(sender, &problem).await;
    }
    let channels = match open_shell(node, place, size).await {
        Ok(channels) => channels,
        Err(problem) => return refuse(sender, &problem).await,
    };
    let TerminalChannels {
        requests,
        texts,
        keeps_open,
        problem: _never_sent,
    } = channels;
    if send_message(&mut sender, &RunnerMessage::Accepted)
        .await
        .is_err()
    {
        return;
    }

    let losing_trust =
        wait_for_lost_trust(check_asker, asked_at, trust_recheck_interval);
    let ending_problem = tokio::select! {
        () = send_texts(&mut sender, texts) => None,
        problem = receive_requests(&mut receiver, &requests) => problem,
        problem = losing_trust => Some(problem),
    };
    drop(keeps_open);
    match ending_problem {
        Some(problem) => refuse(sender, &problem).await,
        None => {
            let _link_closed = sender.close().await;
        }
    }
}

async fn open_shell(
    node: &Node,
    place: TerminalPlace,
    size: TerminalSize,
) -> Result<TerminalChannels, NodeError> {
    let (offered_engine, guard) = match place {
        TerminalPlace::HomeFolder => (None, None),
        TerminalPlace::TaskFolder { .. } => (
            find_offered_engine(node.runner_state())?,
            guard_task_shell(node).await?,
        ),
    };
    let device_files = node.device_files();
    let surroundings = ShellSurroundings {
        roots: WorktreeRoots {
            cache_root: device_files.repository_cache_directory(),
            worktrees_root: device_files.worktrees_directory(),
        },
        offered_engine,
        guard,
    };

    let shells = &node.terminals().shells;
    shells.open(place, size, surroundings).await
}

async fn check_peer(
    node: &Node,
    peer_key: &[u8; ENDPOINT_PUBLIC_KEY_LENGTH],
    place: TerminalPlace,
) -> Result<(), NodeError> {
    let is_allowed = place != TerminalPlace::HomeFolder
        || node
            .device_files()
            .allows(ComputerPermission::OpenTerminals)?;
    if !is_allowed {
        return Err(NodeError::TerminalNotAllowed);
    }
    let asked = node.ask_with_current_keys(|session| async move {
        let devices = session.list_devices().await?;
        Ok((session.identity.device_id(), devices))
    });
    let (own_id, devices) = asked.await?;
    check_terminal_peer(&devices, &own_id, peer_key)
}

async fn send_texts(
    sender: &mut PeerLinkSender,
    mut texts: mpsc::Receiver<String>,
) {
    while let Some(text) = texts.recv().await {
        let message = RunnerMessage::TerminalText { text };
        if send_message(sender, &message).await.is_err() {
            return;
        }
    }
}

async fn receive_requests(
    receiver: &mut PeerLinkReceiver,
    requests: &mpsc::Sender<TerminalRequest>,
) -> Option<NodeError> {
    while let Ok(Some(frame)) = receiver.receive_frame().await {
        let request = match decode_link_message(&frame) {
            Ok(ClientMessage::Terminal { request }) => request,
            Ok(_) => return None,
            Err(problem) => return Some(problem),
        };
        if let Err(problem) = check_terminal_request(&request) {
            return Some(problem);
        }
        requests.send(request).await.ok()?;
    }
    None
}
