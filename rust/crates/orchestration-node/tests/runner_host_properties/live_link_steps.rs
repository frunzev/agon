use std::sync::{LazyLock, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use orchestration_api::work::RunEvent;
use orchestration_core::identifiers::RunId;
use orchestration_node::link_point::LinkPoint;
use orchestration_node::live_link_messages::{
    ClientMessage, RunnerMessage, decode_link_message, encode_link_message,
};
use orchestration_p2p::endpoint_secret::EndpointSecret;
use orchestration_p2p::peer_link::{PeerLink, PeerLinkReceiver};
use tokio::runtime::{Builder, Runtime};
use tokio::time::{Instant, timeout};

use crate::runner_bridge_properties::file_host_fixture::{
    FileHost, file_host,
};
use crate::runner_host_properties::run_view_steps::finish_new_run;
use crate::runner_launch_properties::launch_desk::wait_for_own_address;
use crate::support::link_points::open_point;
use crate::support::test_device::{TestDevice, describe};
use crate::support::two_nodes::{RunnerJoin, pair_runner};

pub const REPLY_LIMIT: Duration = Duration::from_secs(20);
pub const QUIET_PERIOD: Duration = Duration::from_secs(3);
const LINK_LIMIT: Duration = Duration::from_secs(30);
const LINK_WORKER_THREADS: usize = 4;
const OTHER_RUNNER_NAME: &str = "other-runner";
const RUNNER_HUNG_UP: &str = "the runner hung up";
const LINK_STAYED_OPEN: &str = "the runner kept the link open";

#[derive(Debug)]
pub struct LinkSide {
    pub host: &'static FileHost,
    pub runtime: Runtime,
    pub client: LinkPoint,
    pub other_runner: LinkPoint,
    pub shared_run: RunId,
    pub lone_run: RunId,
    lone_run_turn: Mutex<()>,
}

impl LinkSide {
    pub fn take_lone_run_turn(&self) -> MutexGuard<'_, ()> {
        self.lone_run_turn
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }
}

static LINK_SIDE: LazyLock<Result<LinkSide, String>> =
    LazyLock::new(open_link_side);

pub fn link_side() -> Result<&'static LinkSide, String> {
    LINK_SIDE.as_ref().map_err(Clone::clone)
}

fn open_link_side() -> Result<LinkSide, String> {
    let host = file_host()?;
    let runtime = Builder::new_multi_thread()
        .worker_threads(LINK_WORKER_THREADS)
        .enable_all()
        .build()
        .map_err(describe)?;
    let other_runner_secret = pair_another_runner(host)?;
    let (client, other_runner) = {
        let _entered = runtime.enter();
        (
            open_point(&host.client_secret).map_err(describe)?,
            open_point(&other_runner_secret).map_err(describe)?,
        )
    };
    let shared_run = finish_new_run(host)?;
    let lone_run = finish_new_run(host)?;
    Ok(LinkSide {
        host,
        runtime,
        client,
        other_runner,
        shared_run,
        lone_run,
        lone_run_turn: Mutex::new(()),
    })
}

fn pair_another_runner(host: &FileHost) -> Result<EndpointSecret, String> {
    let runner = TestDevice::start()?;
    pair_runner(RunnerJoin {
        server_address: &host.nodes.server.address,
        client: &host.nodes.client,
        run_on_runner: &|command| runner.run(command),
        workspace_id: &host.nodes.workspace_id,
        device_name: OTHER_RUNNER_NAME,
    })?;
    wait_for_own_address(&runner)?;
    runner.load_peer_secret()
}

pub async fn open_link(
    caller: &LinkPoint,
    host: &FileHost,
) -> Result<PeerLink, String> {
    let calling = caller.call_device(&host.runner_address);
    let answer = timeout(LINK_LIMIT, calling).await.map_err(describe)?;
    answer.map_err(describe)
}

pub async fn send_frame(
    link: &mut PeerLink,
    frame: &[u8],
) -> Result<(), String> {
    link.sender.send_frame(frame).await.map_err(describe)
}

pub async fn send_client_message(
    link: &mut PeerLink,
    message: &ClientMessage,
) -> Result<(), String> {
    let frame = encode_link_message(message).map_err(describe)?;
    send_frame(link, &frame).await
}

pub async fn receive_message(
    link: &mut PeerLink,
) -> Result<RunnerMessage, String> {
    receive_message_from(&mut link.receiver).await
}

pub async fn receive_message_from(
    receiver: &mut PeerLinkReceiver,
) -> Result<RunnerMessage, String> {
    let next_frame = receiver.receive_frame();
    let arrived_frame = timeout(REPLY_LIMIT, next_frame)
        .await
        .map_err(describe)?
        .map_err(describe)?;
    let frame = arrived_frame.ok_or_else(|| RUNNER_HUNG_UP.to_owned())?;
    decode_link_message(&frame).map_err(describe)
}

pub async fn collect_frames_until_end(
    link: &mut PeerLink,
) -> Result<Vec<Vec<u8>>, String> {
    let deadline = Instant::now() + REPLY_LIMIT;
    let mut frames = Vec::new();
    loop {
        let remaining = deadline.saturating_duration_since(Instant::now());
        let receiving = link.receiver.receive_frame();
        let Ok(received) = timeout(remaining, receiving).await else {
            return Err(LINK_STAYED_OPEN.to_owned());
        };
        match received {
            Ok(Some(frame)) => frames.push(frame),
            Ok(None) | Err(_) => return Ok(frames),
        }
    }
}

pub async fn count_frames_until_end(
    link: &mut PeerLink,
) -> Result<usize, String> {
    let frames = collect_frames_until_end(link).await?;
    Ok(frames.len())
}

pub async fn ask(
    caller: &LinkPoint,
    host: &FileHost,
    message: &ClientMessage,
) -> Result<RunnerMessage, String> {
    let mut link = open_link(caller, host).await?;
    send_client_message(&mut link, message).await?;
    receive_message(&mut link).await
}

pub async fn watch(
    side: &LinkSide,
    run_id: RunId,
) -> Result<PeerLink, String> {
    let mut link = open_link(&side.client, side.host).await?;
    send_client_message(&mut link, &ClientMessage::Watch { run_id }).await?;
    let reply = receive_message(&mut link).await?;
    if reply != RunnerMessage::Accepted {
        return Err(format!("the watch was not accepted: {reply:?}"));
    }
    Ok(link)
}

pub async fn close_link(link: PeerLink) -> Result<(), String> {
    let closing = link.sender.close();
    let closed = timeout(LINK_LIMIT, closing).await.map_err(describe)?;
    closed.map_err(describe)
}

pub fn read_chat_texts(message: &RunnerMessage) -> Vec<String> {
    let mut texts = Vec::new();
    let RunnerMessage::Events { events } = message else {
        return texts;
    };
    for event in events {
        if let RunEvent::ChatAppended { message } = event {
            texts.push(message.text.clone());
        }
    }
    texts
}

pub fn has_chat(message: &RunnerMessage, text: &str) -> bool {
    let texts = read_chat_texts(message);
    texts.iter().any(|known| known == text)
}

pub async fn wait_for_chat(
    link: &mut PeerLink,
    text: &str,
) -> Result<Vec<RunnerMessage>, String> {
    let mut received = Vec::new();
    loop {
        let message = receive_message(link).await?;
        let is_found = has_chat(&message, text);
        received.push(message);
        if is_found {
            return Ok(received);
        }
    }
}
