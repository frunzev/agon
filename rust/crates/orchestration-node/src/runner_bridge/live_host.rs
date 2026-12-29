use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use orchestration_api::work::RunEvent;
use orchestration_core::identifiers::RunId;
use orchestration_core::peer_address::ENDPOINT_PUBLIC_KEY_LENGTH;
use orchestration_p2p::peer_endpoint::PeerEndpoint;
use orchestration_p2p::peer_link::{
    PeerLink, PeerLinkReceiver, PeerLinkSender,
};
use tokio::runtime::Handle;
use tokio::sync::mpsc::Receiver;
use tokio::task::JoinHandle;
use tokio::time::{sleep, timeout};

use super::file_host::answer_file_request;
use super::node_runner_server::NodeRunnerServer;
use super::run_watchers::{RunWatchers, tell_link_changes};
use super::terminal_host::serve_terminal;
use crate::live_link_messages::{
    ClientMessage, RunnerMessage, decode_link_message, encode_link_message,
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
        Err(problem) => return refuse(sender, &problem).await,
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
            let reader_key = sender.remote_public_key();
            let answering = answer_file_request(
                &server,
                &cache_root,
                &reader_key,
                request,
            );
            match answering.await {
                Ok(answer) => {
                    let answered = RunnerMessage::Answered { answer };
                    finish_with(sender, &answered).await;
                }
                Err(problem) => refuse(sender, &problem).await,
            }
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
            refuse(sender, &NodeError::MalformedLinkMessage(reason)).await;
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

async fn serve_watcher(
    server: &NodeRunnerServer,
    watchers: &RunWatchers,
    mut sender: PeerLinkSender,
    mut receiver: PeerLinkReceiver,
    run_id: RunId,
    trust_recheck_interval: Duration,
) {
    let watcher_key = sender.remote_public_key();
    if let Err(problem) = server.authorize_watcher(run_id, &watcher_key).await
    {
        return refuse(sender, &problem).await;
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
    let losing_trust = wait_for_lost_trust(
        server,
        run_id,
        &watcher_key,
        trust_recheck_interval,
    );
    let lost_trust = tokio::select! {
        () = forward_live_updates(updates, &mut sender) => None,
        _last_word = receiver.receive_frame() => None,
        problem = losing_trust => Some(problem),
        never = tell_link_changes(server, run_id, first_link, &connection) =>
            match never {},
    };
    if let Some(problem) = lost_trust {
        refuse(sender, &problem).await;
    }
    watchers.see_off(server, run_id).await;
}

async fn wait_for_lost_trust(
    server: &NodeRunnerServer,
    run_id: RunId,
    watcher_key: &[u8; ENDPOINT_PUBLIC_KEY_LENGTH],
    trust_recheck_interval: Duration,
) -> NodeError {
    loop {
        sleep(trust_recheck_interval).await;
        let checked = server.authorize_watcher(run_id, watcher_key).await;
        if let Err(problem @ NodeError::UntrustedPeer) = checked {
            return problem;
        }
    }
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
