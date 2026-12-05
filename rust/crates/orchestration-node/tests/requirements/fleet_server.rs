use std::net::TcpListener as StandardTcpListener;
use std::path::Path;
use std::sync::Arc;
use std::thread::{self, JoinHandle};
use std::time::Duration;

use chrono::TimeDelta;
use orchestration_server::{
    Clock, EVENTS_LONG_POLL_TIMEOUT, Server, ServerSettings, ServerTimings,
    SharedServer, StoredState, serve_app_server,
};
use tempfile::TempDir;
use tokio::sync::oneshot;

use crate::fleet_text::describe;

const LOOPBACK_ADDRESS: &str = "127.0.0.1:0";
const ADDRESS_SCHEME: &str = "http://";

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
        let listener =
            StandardTcpListener::bind(LOOPBACK_ADDRESS).map_err(describe)?;
        listener.set_nonblocking(true).map_err(describe)?;
        let local_address = listener.local_addr().map_err(describe)?;
        let address = format!("{ADDRESS_SCHEME}{local_address}");

        let data_directory = TempDir::new().map_err(describe)?;
        let settings = ServerSettings {
            data_directory: data_directory.path().to_path_buf(),
            public_address: address.clone(),
            long_poll_timeout: EVENTS_LONG_POLL_TIMEOUT,
            timings: FLEET_TIMINGS,
        };
        let server = Server::open(settings, clock).map_err(describe)?;
        let server: SharedServer = Arc::new(server);

        let (shutdown, shutdown_signal) = oneshot::channel();
        let served_server = Arc::clone(&server);
        let serving_thread = thread::spawn(move || {
            serve_until_stopped(listener, served_server, shutdown_signal);
        });
        Ok(Self {
            address,
            server,
            shutdown: Some(shutdown),
            serving_thread: Some(serving_thread),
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

fn serve_until_stopped(
    listener: StandardTcpListener,
    server: SharedServer,
    shutdown_signal: oneshot::Receiver<()>,
) {
    let Ok(runtime) = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
    else {
        return;
    };
    runtime.block_on(async move {
        let Ok(listener) = tokio::net::TcpListener::from_std(listener) else {
            return;
        };
        tokio::select! {
            serving_outcome = serve_app_server(listener, server) => {
                if let Err(error) = serving_outcome {
                    eprintln!("the fleet server stopped: {error}");
                }
            }
            _ = shutdown_signal => {}
        }
    });
}
