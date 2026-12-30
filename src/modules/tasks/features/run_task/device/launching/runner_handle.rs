use std::sync::Arc;
use std::time::Duration;

use tokio::runtime::Handle;
use tokio::sync::{Mutex, oneshot};
use tokio::task::JoinHandle;

use super::live_host::start_live_host;
use crate::devices::PeerEndpoint;
use crate::tasks::features::run_task::{
    NodeRunnerServer, RunnerConfiguration, run_runner,
};

const TRUST_RECHECK_INTERVAL: Duration = Duration::from_secs(5);

pub type RunnerTurn = Arc<Mutex<()>>;

#[derive(Debug)]
pub struct RunnerHandle {
    shutdown_sender: oneshot::Sender<()>,
    live_host_task: JoinHandle<()>,
    server: Arc<NodeRunnerServer>,
}

impl RunnerHandle {
    pub(crate) fn start(
        runtime: &Handle,
        endpoint: Arc<PeerEndpoint>,
        server: NodeRunnerServer,
        configuration: RunnerConfiguration,
        runner_turn: RunnerTurn,
    ) -> Self {
        let (shutdown_sender, shutdown_receiver) = oneshot::channel();
        let shutdown = async move {
            shutdown_receiver.await.unwrap_or_default();
        };
        let server = Arc::new(server);
        let cache_root = configuration.worktree_roots.cache_root.clone();
        let live_host_task = start_live_host(
            runtime,
            endpoint,
            Arc::clone(&server),
            cache_root,
            TRUST_RECHECK_INTERVAL,
        );
        let working_server = Arc::clone(&server);
        runtime.spawn(async move {
            let _turn = runner_turn.lock_owned().await;
            run_runner(working_server, &configuration, shutdown).await
        });
        Self {
            shutdown_sender,
            live_host_task,
            server,
        }
    }

    pub(crate) fn end(self) {
        self.live_host_task.abort();
        self.server.dismiss_live_watchers();
        drop(self.shutdown_sender);
    }
}
