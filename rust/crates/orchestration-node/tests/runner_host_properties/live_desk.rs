use std::sync::{Arc, LazyLock};
use std::time::Duration;

use orchestration_api::work::RunEventsRequest;
use orchestration_core::peer_address::PeerAddress;
use orchestration_core::run::ChatAuthor;
use orchestration_node::link_point::LinkPoint;
use orchestration_node::live_link_messages::{ClientMessage, RunnerMessage};
use orchestration_node::runner_bridge::start_live_host;
use orchestration_p2p::peer_link::PeerLink;
use orchestration_runner::runner_server::RunnerServer;
use tempfile::TempDir;
use tokio::runtime::Runtime;
use tokio::time::timeout;
use uuid::Uuid;

use crate::node_runtime_properties::listening_peer::start_listening_peer;
use crate::node_runtime_properties::peer_publishing::wait_for_announcement;
use crate::node_runtime_properties::separate_runner::pair_separate_runner;
use crate::runner_launch_properties::server_desk::chat_event;
use crate::support::command_builders::prepare_workspace;
use crate::support::link_points::open_point;
use crate::support::live_link_exchange::exchange_message;
use crate::support::runner_access::{
    ClaimedRun, claim_task_with, started_task_command, test_runtime,
};
use crate::support::test_device::{StoppedDevice, describe};

const LINK_LIMIT: Duration = Duration::from_secs(30);
const TRUST_RECHECK_INTERVAL: Duration = Duration::from_secs(5);
const WATCHED_DETAILS: &str = "Watch the live runner";

#[derive(Debug)]
pub struct LiveDesk {
    pub runtime: Runtime,
    claimed: ClaimedRun,
    client: LinkPoint,
    runner_address: PeerAddress,
    _runner_runtime: Runtime,
    _cache_root: TempDir,
    _runner_device: StoppedDevice,
}

static LIVE_DESK: LazyLock<Result<LiveDesk, String>> =
    LazyLock::new(open_live_desk);

pub fn live_desk() -> Result<&'static LiveDesk, String> {
    LIVE_DESK.as_ref().map_err(Clone::clone)
}

pub fn unique_text(generated: &str) -> String {
    format!("{} {generated}", Uuid::new_v4())
}

fn open_live_desk() -> Result<LiveDesk, String> {
    let prepared = prepare_workspace()?;
    let separate_runner = pair_separate_runner(&prepared)?;
    wait_for_announcement(&prepared.device)?;
    let client_secret = prepared.device.load_peer_secret()?;
    let runtime = test_runtime()?;
    let client = {
        let _entered = runtime.enter();
        open_point(&client_secret).map_err(describe)?
    };

    let task_command = started_task_command(&prepared, WATCHED_DETAILS);
    let claimed =
        claim_task_with(separate_runner.server, prepared, &task_command)?;
    let listening = start_listening_peer(client.address())?;
    let cache_root = TempDir::new().map_err(describe)?;
    start_live_host(
        listening.runtime.handle(),
        listening.link_point.endpoint(),
        Arc::clone(&claimed.runner),
        cache_root.path().to_path_buf(),
        TRUST_RECHECK_INTERVAL,
    );
    Ok(LiveDesk {
        runtime,
        claimed,
        client,
        runner_address: listening.link_point.address(),
        _runner_runtime: listening.runtime,
        _cache_root: cache_root,
        _runner_device: separate_runner.device,
    })
}

impl LiveDesk {
    pub async fn watch(&self) -> Result<PeerLink, String> {
        let calling = self.client.call_device(&self.runner_address);
        let called = timeout(LINK_LIMIT, calling).await.map_err(describe)?;
        let mut link = called.map_err(describe)?;
        let request = ClientMessage::Watch {
            run_id: self.claimed.assignment.run.id,
        };
        let reply = exchange_message(&mut link, &request).await?;
        if reply != RunnerMessage::Accepted {
            return Err(format!("the watch was not accepted: {reply:?}"));
        }
        Ok(link)
    }

    pub async fn post_chat(&self, text: &str) -> Result<(), String> {
        let request = RunEventsRequest {
            batch_id: None,
            events: vec![chat_event(ChatAuthor::Agent, text)],
        };
        let run_id = self.claimed.assignment.run.id;
        let posting = self.claimed.runner.post_run_events(run_id, &request);
        posting.await.map_err(describe)
    }
}
