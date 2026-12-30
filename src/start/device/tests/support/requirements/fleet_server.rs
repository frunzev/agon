use std::fs;
use std::future::pending;
use std::net::TcpListener as StandardTcpListener;
use std::path::Path;
use std::sync::Arc;
use std::thread::JoinHandle;
use std::time::Duration;

use agon_modules::devices::{
    EVENTS_LONG_POLL_TIMEOUT, Server, ServerSettings, ServerTimings,
    SharedServer, StoredState, serve_app_server,
};
use agon_shared::clock::{Clock, SystemClock};
use agon_shared::ids::DeviceId;
use chrono::TimeDelta;
use tempfile::TempDir;
use tokio::sync::oneshot;

use crate::support::error_description::describe;
use crate::support::thread_serving::{
    ADDRESS_SCHEME, BoundListener, ServingThread, bind_listener,
    bind_on_loopback, spawn_serving_thread,
};
use crate::support::waiting::wait_for;

const SERVER_NAME: &str = "fleet server";
const STATE_FILE_NAME: &str = "state.json";
const REBIND_LIMIT: Duration = Duration::from_secs(20);

pub const FLEET_TIMINGS: ServerTimings = ServerTimings {
    scheduler_interval: Duration::from_secs(1),
    runner_presence_timeout: TimeDelta::seconds(10),
    abandoned_step_timeout: TimeDelta::seconds(30),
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
        let server = open_server(data_directory.path(), &bound, clock)?;
        let serving = serve(bound.listener, &server);
        Ok(Self {
            address: bound.address,
            server,
            shutdown: Some(serving.shutdown),
            serving_thread: Some(serving.thread),
            data_directory,
        })
    }

    pub fn restart(&mut self, clock: Arc<dyn Clock>) -> Result<(), String> {
        self.stop();
        let listen_address = self
            .address
            .strip_prefix(ADDRESS_SCHEME)
            .ok_or("the server address has no scheme")?;
        let listener = wait_for(REBIND_LIMIT, "the port to be free", || {
            Ok(bind_listener(listen_address).ok())
        })?;
        let bound = BoundListener {
            listener,
            address: self.address.clone(),
        };
        self.server = open_server(self.data_directory.path(), &bound, clock)?;
        let serving = serve(bound.listener, &self.server);
        self.shutdown = Some(serving.shutdown);
        self.serving_thread = Some(serving.thread);
        Ok(())
    }

    pub fn rewrite_state(
        &mut self,
        change: impl FnOnce(&mut StoredState),
    ) -> Result<(), String> {
        self.stop();
        let mut state = self.read_stored_state()?;
        change(&mut state);
        let state_path = self.data_directory.path().join(STATE_FILE_NAME);
        let state_bytes = serde_json::to_vec(&state).map_err(describe)?;
        fs::write(state_path, state_bytes).map_err(describe)?;
        self.restart(Arc::new(SystemClock))
    }

    pub fn stop(&mut self) {
        if let Some(shutdown) = self.shutdown.take() {
            let _already_stopped = shutdown.send(());
        }
        if let Some(serving_thread) = self.serving_thread.take() {
            let _serving_outcome = serving_thread.join();
        }
    }

    pub fn read_setup_code(&self) -> Result<String, String> {
        let setup_code = self.server.read_setup_code().map_err(describe)?;
        setup_code.ok_or_else(|| "the server has no open setup code".into())
    }

    pub fn has_heard(&self, device_id: &str) -> Result<bool, String> {
        let presence = self.server.presence_snapshot().map_err(describe)?;
        Ok(presence.contains_key(&DeviceId(device_id.to_owned())))
    }

    pub fn read_stored_state(&self) -> Result<StoredState, String> {
        self.server.snapshot_state().map_err(describe)
    }

    pub fn data_folder(&self) -> &Path {
        self.data_directory.path()
    }
}

fn open_server(
    data_directory: &Path,
    bound: &BoundListener,
    clock: Arc<dyn Clock>,
) -> Result<SharedServer, String> {
    let settings = ServerSettings {
        data_directory: data_directory.to_path_buf(),
        public_address: bound.address.clone(),
        long_poll_timeout: EVENTS_LONG_POLL_TIMEOUT,
        timings: FLEET_TIMINGS,
    };
    let server = Server::open(settings, clock).map_err(describe)?;
    Ok(Arc::new(server))
}

fn serve(
    listener: StandardTcpListener,
    server: &SharedServer,
) -> ServingThread {
    let served_server = Arc::clone(server);
    spawn_serving_thread(
        listener,
        |listener| async {
            serve_app_server(listener, served_server, pending()).await;
            Ok(())
        },
        SERVER_NAME,
    )
}

impl Drop for FleetServer {
    fn drop(&mut self) {
        self.stop();
    }
}
