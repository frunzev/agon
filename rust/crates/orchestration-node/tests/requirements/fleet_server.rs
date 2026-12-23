use std::future::pending;
use std::path::Path;
use std::sync::Arc;
use std::thread::JoinHandle;
use std::time::Duration;

use chrono::TimeDelta;
use orchestration_server::{
    Clock, EVENTS_LONG_POLL_TIMEOUT, Server, ServerSettings, ServerTimings,
    SharedServer, StoredState, serve_app_server,
};
use tempfile::TempDir;
use tokio::sync::oneshot;

use crate::fleet_text::describe;
use crate::thread_serving::{bind_on_loopback, spawn_serving_thread};

const SERVER_NAME: &str = "fleet server";

pub const FLEET_TIMINGS: ServerTimings = ServerTimings {
    scheduler_interval: Duration::from_secs(1),
    runner_presence_timeout: TimeDelta::seconds(10),
    abandoned_step_timeout: TimeDelta::seconds(10),
};

#[derive(Debug)]
pub struct FleetServer {
    pub address: String,
    server: SharedServer,
    shutdown: Option<oneshot::Sender<()>>,
    serving_thread: Option<JoinHandle<()>>,
    data_directory: TempDir,
}

impl FleetServer {
    pub fn start_with_clock(clock: Arc<dyn Clock>) -> Result<Self, String> {
        let bound = bind_on_loopback()?;

        let data_directory = TempDir::new().map_err(describe)?;
        let settings = ServerSettings {
            data_directory: data_directory.path().to_path_buf(),
            public_address: bound.address.clone(),
            long_poll_timeout: EVENTS_LONG_POLL_TIMEOUT,
            timings: FLEET_TIMINGS,
        };
        let server = Server::open(settings, clock).map_err(describe)?;
        let server: SharedServer = Arc::new(server);

        let served_server = Arc::clone(&server);
        let serving = spawn_serving_thread(
            bound.listener,
            |listener| serve_app_server(listener, served_server, pending()),
            SERVER_NAME,
        );
        Ok(Self {
            address: bound.address,
            server,
            shutdown: Some(serving.shutdown),
            serving_thread: Some(serving.thread),
            data_directory,
        })
    }

    pub fn read_setup_code(&self) -> Result<String, String> {
        let setup_code = self.server.read_setup_code().map_err(describe)?;
        setup_code.ok_or_else(|| "the server has no open setup code".into())
    }

    pub fn read_stored_state(&self) -> Result<StoredState, String> {
        self.server.snapshot_state().map_err(describe)
    }

    pub fn data_folder(&self) -> &Path {
        self.data_directory.path()
    }
}

impl Drop for FleetServer {
    fn drop(&mut self) {
        if let Some(shutdown) = self.shutdown.take() {
            let _already_stopped = shutdown.send(());
        }
        if let Some(serving_thread) = self.serving_thread.take() {
            let _serving_outcome = serving_thread.join();
        }
    }
}
