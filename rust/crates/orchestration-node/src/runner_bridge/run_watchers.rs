use std::collections::BTreeMap;
use std::convert::Infallible;
use std::time::Duration;

use orchestration_api::work::{RunEvent, RunEventsRequest};
use orchestration_core::device::RunnerLink;
use orchestration_core::identifiers::RunId;
use orchestration_core::run_links::is_connected;
use orchestration_p2p::peer_connection::PeerConnection;
use tokio::sync::Mutex;
use tokio::time::sleep;

use super::node_runner_server::NodeRunnerServer;

const LINK_CHECK_PAUSE: Duration = Duration::from_secs(1);

#[derive(Debug, Default)]
pub(crate) struct RunWatchers {
    watcher_counts: Mutex<BTreeMap<RunId, usize>>,
}

impl RunWatchers {
    pub(crate) async fn welcome(
        &self,
        server: &NodeRunnerServer,
        run_id: RunId,
        link: RunnerLink,
    ) {
        let mut watcher_counts = self.watcher_counts.lock().await;
        let watcher_count = watcher_counts.entry(run_id).or_default();
        *watcher_count += 1;
        post_link_change(server, run_id, link).await;
    }

    pub(crate) async fn see_off(
        &self,
        server: &NodeRunnerServer,
        run_id: RunId,
    ) {
        let mut watcher_counts = self.watcher_counts.lock().await;
        let watcher_count = watcher_counts.entry(run_id).or_default();
        *watcher_count = watcher_count.saturating_sub(1);
        if *watcher_count > 0 {
            return;
        }
        watcher_counts.remove(&run_id);
        post_link_change(server, run_id, RunnerLink::Unreachable).await;
    }
}

pub(crate) async fn tell_link_changes(
    server: &NodeRunnerServer,
    run_id: RunId,
    first_link: RunnerLink,
    connection: &PeerConnection,
) -> Infallible {
    let mut told_link = first_link;
    loop {
        let read_link = || connection.link_kind();
        told_link = wait_for_other_link(told_link, read_link).await;
        post_link_change(server, run_id, told_link).await;
    }
}

pub async fn wait_for_other_link(
    told_link: RunnerLink,
    read_link: impl Fn() -> RunnerLink,
) -> RunnerLink {
    loop {
        sleep(LINK_CHECK_PAUSE).await;
        let link = read_link();
        if is_connected(link) && link != told_link {
            return link;
        }
    }
}

async fn post_link_change(
    server: &NodeRunnerServer,
    run_id: RunId,
    link: RunnerLink,
) {
    let request = RunEventsRequest {
        batch_id: None,
        events: vec![RunEvent::LinkChanged { link }],
    };
    let _link_recorded = server.post_sealed(run_id, &request).await;
}
