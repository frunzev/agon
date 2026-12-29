use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use orchestration_api::work::RunEvent;
use orchestration_core::identifiers::RunId;
use orchestration_p2p::peer_endpoint::PeerEndpoint;
use orchestration_p2p::peer_link::{
    PeerLink, PeerLinkReceiver, PeerLinkSender,
};
use tokio::runtime::Handle;
use tokio::sync::mpsc::Receiver;
use tokio::task::JoinHandle;
use tokio::time::{Instant, timeout};

use super::file_host::{authorize_file_reader, read_repository_copy};
use super::node_runner_server::NodeRunnerServer;
use super::run_watchers::{RunWatchers, tell_link_changes};
use super::terminal_host::serve_terminal;
use super::trust_rechecking::wait_for_lost_trust;
use crate::live_link_messages::{
    ClientMessage, FileRequest, RunnerMessage, decode_link_message,
    encode_link_message,
};
use crate::node_error::NodeError;

const EXPECTED_FIRST_REQUEST: &str =
    "the first message must ask to watch a run, for files or a terminal";
const FIRST_MESSAGE_LIMIT: Duration = Duration::from_secs(10);

pub fn start_live_host(
    runtime: &Handle,
    endpoint: Arc<PeerEndpoint>,
    server: Arc<NodeRunnerServer>,
    cache_root: PathBuf,
    trust_recheck_interval: Duration,
) -> JoinHandle<()> {
    let watchers = Arc::new(RunWatchers::default());
    let serving = endpoint.serve_links(move |link| {
        let peer_server = Arc::clone(&server);
        let peer_watchers = Arc::clone(&watchers);
        let peer_cache_root = cache_root.clone();
        tokio::spawn(serve_peer(
            peer_server,
            peer_watchers,
            peer_cache_root,
            link,
            trust_recheck_interval,
        ));
    });
    runtime.spawn(serving)
}

async fn serve_peer(
    server: Arc<NodeRunnerServer>,
    watchers: Arc<RunWatchers>,
    cache_root: PathBuf,
    link: PeerLink,
    trust_recheck_interval: Duration,
) {
    let PeerLink {
        sender,
        mut receiver,
    } = link;
    let first_message = match read_first_message(&mut receiver).await {
        Ok(first_message) => first_message,
        Err(problem) => return refuse_unchecked(sender, &problem).await,
    };
    match first_message {
        ClientMessage::Watch { run_id } => {
            serve_watcher(
                &server,
                &watchers,
                sender,
                receiver,
                run_id,
                trust_recheck_interval,
            )
            .await;
        }
        ClientMessage::Browse { request } => {
            serve_file_reader(&server, &cache_root, sender, request).await;
        }
        ClientMessage::OpenTerminal { place, size } => {
            serve_terminal(
                server.node(),
                sender,
                receiver,
                place,
                size,
                trust_recheck_interval,
            )
            .await;
        }
        ClientMessage::Terminal { .. } => {
            let reason = EXPECTED_FIRST_REQUEST.to_owned();
            let problem = NodeError::MalformedLinkMessage(reason);
            refuse_unchecked(sender, &problem).await;
        }
    }
}

async fn read_first_message(
    receiver: &mut PeerLinkReceiver,
) -> Result<ClientMessage, NodeError> {
    let receiving = receiver.receive_frame();
    let Ok(first_reading) = timeout(FIRST_MESSAGE_LIMIT, receiving).await
    else {
        return Err(NodeError::LinkRequestTimedOut);
    };
    let first_frame =
        first_reading?.ok_or(NodeError::LinkClosedBeforeRequest)?;
    decode_link_message(&first_frame)
}

async fn serve_file_reader(
    server: &NodeRunnerServer,
    cache_root: &Path,
    sender: PeerLinkSender,
    request: FileRequest,
) {
    let reader_key = sender.remote_public_key();
    let repository = request.repository();
    let checked = authorize_file_reader(server, &reader_key, repository).await;
    let (session, projects) = match checked {
        Ok(checked) => checked,
        Err(problem) => return refuse_unchecked(sender, &problem).await,
    };
    let reading =
        read_repository_copy(&session, &projects, cache_root, request);
    match reading.await {
        Ok(answer) => {
            finish_with(sender, &RunnerMessage::Answered { answer }).await;
        }
        Err(problem) => refuse(sender, &problem).await,
    }
}

async fn serve_watcher(
    server: &NodeRunnerServer,
    watchers: &RunWatchers,
    mut sender: PeerLinkSender,
    mut receiver: PeerLinkReceiver,
    run_id: RunId,
    trust_recheck_interval: Duration,
) {
    let watcher_key = sender.remote_public_key();
    let check_watcher = || server.authorize_watcher(run_id, &watcher_key);
    let asked_at = Instant::now();
    if let Err(problem) = check_watcher().await {
        return refuse_unchecked(sender, &problem).await;
    }
    let updates = server.subscribe_to_live_updates(run_id);
    if send_message(&mut sender, &RunnerMessage::Accepted)
        .await
        .is_err()
    {
        return;
    }

    let connection = sender.connection().clone();
    let first_link = connection.link_kind();
    watchers.welcome(server, run_id, first_link).await;
    let losing_trust =
        wait_for_lost_trust(check_watcher, asked_at, trust_recheck_interval);
    let lost_trust = tokio::select! {
        biased;
        problem = losing_trust => Some(problem),
        () = forward_live_updates(updates, &mut sender) => None,
        _last_word = receiver.receive_frame() => None,
        never = tell_link_changes(server, run_id, first_link, &connection) =>
            match never {},
    };
    if let Some(problem) = lost_trust {
        refuse(sender, &problem).await;
    }
    watchers.see_off(server, run_id).await;
}

pub(super) async fn refuse_unchecked(
    sender: PeerLinkSender,
    problem: &NodeError,
) {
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

pub(super) async fn refuse(sender: PeerLinkSender, problem: &NodeError) {
    let refusal = RunnerMessage::Refused {
        reason: problem.to_string(),
    };
    finish_with(sender, &refusal).await;
}

async fn finish_with(mut sender: PeerLinkSender, message: &RunnerMessage) {
    let _message_sent = send_message(&mut sender, message).await;
    let _link_closed = sender.close().await;
}

async fn forward_live_updates(
    mut updates: Receiver<Vec<RunEvent>>,
    sender: &mut PeerLinkSender,
) {
    while let Some(events) = updates.recv().await {
        let message = RunnerMessage::Events { events };
        if send_message(sender, &message).await.is_err() {
            return;
        }
    }
}

pub(super) async fn send_message(
    sender: &mut PeerLinkSender,
    message: &RunnerMessage,
) -> Result<(), NodeError> {
    let frame = encode_link_message(message)?;
    sender.send_frame(&frame).await?;
    Ok(())
}
