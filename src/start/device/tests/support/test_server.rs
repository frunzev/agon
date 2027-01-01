use std::fs;
use std::future::IntoFuture;
use std::net::TcpListener as StandardTcpListener;
use std::path::Path;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Instant;

use agon_modules::devices::build_router;
use agon_shared::clock::SystemClock;
use agon_shared::encryption::RequestReceiver;
use axum::body::{Body, to_bytes};
use axum::extract::{Request, State};
use axum::middleware::{Next, from_fn_with_state};
use axum::response::Response;
use serde_json::Value;
use tempfile::TempDir;

use crate::support::error_description::describe;
use crate::support::server_opening::{open_server, read_setup_code_in};
use crate::support::thread_serving::{
    ADDRESS_SCHEME, ServingThread, bind_listener, bind_on_loopback,
    spawn_serving_thread,
};

const REQUEST_BODY_LIMIT: usize = 16 * 1024 * 1024;
const SERVER_NAME: &str = "test server";
const STATE_FILE_NAME: &str = "state.json";

#[derive(Clone, Debug)]
pub struct RecordedRequest {
    pub method: String,
    pub path: String,
    pub body: Vec<u8>,
    pub status: u16,
    pub answered_at: Instant,
}

type Recording = Arc<Mutex<Vec<RecordedRequest>>>;

#[derive(Debug)]
pub struct TestServer {
    pub address: String,
    recording: Recording,
    data_directory: TempDir,
    serving: Mutex<Option<ServingThread>>,
}

impl TestServer {
    pub fn start() -> Result<Self, String> {
        let bound = bind_on_loopback()?;
        let data_directory = TempDir::new().map_err(describe)?;
        let recording = Recording::default();
        let serving = TestServer::serve(
            bound.listener,
            &bound.address,
            data_directory.path(),
            &recording,
        )?;
        Ok(Self {
            address: bound.address,
            recording,
            data_directory,
            serving: Mutex::new(Some(serving)),
        })
    }

    pub fn data_folder(&self) -> &Path {
        self.data_directory.path()
    }

    pub fn is_running(&self) -> bool {
        self.lock_serving().is_some()
    }

    pub fn stop(&self) -> Result<(), String> {
        let serving = self
            .lock_serving()
            .take()
            .ok_or("the test server is not running")?;
        serving
            .shutdown
            .send(())
            .map_err(|()| "the test server had already stopped")?;
        serving
            .thread
            .join()
            .map_err(|_| "the test server thread panicked".to_owned())
    }

    pub fn start_again(&self) -> Result<(), String> {
        let listen_address = self.address.trim_start_matches(ADDRESS_SCHEME);
        let listener = bind_listener(listen_address)?;
        self.start_at(listener, &self.address)
    }

    pub fn start_elsewhere(&self) -> Result<String, String> {
        let bound = bind_on_loopback()?;
        self.start_at(bound.listener, &bound.address)?;
        Ok(bound.address)
    }

    fn start_at(
        &self,
        listener: StandardTcpListener,
        address: &str,
    ) -> Result<(), String> {
        let mut serving = self.lock_serving();
        if serving.is_some() {
            return Err("the test server is already running".to_owned());
        }
        *serving = Some(TestServer::serve(
            listener,
            address,
            self.data_directory.path(),
            &self.recording,
        )?);
        Ok(())
    }

    fn serve(
        standard_listener: StandardTcpListener,
        address: &str,
        data_directory: &Path,
        recording: &Recording,
    ) -> Result<ServingThread, String> {
        let clock = Arc::new(SystemClock);
        let server = open_server(address, data_directory, clock)?;
        let router =
            build_router(Arc::new(server), RequestReceiver::WebServer).layer(
                from_fn_with_state(Arc::clone(recording), record_request),
            );
        Ok(spawn_serving_thread(
            standard_listener,
            |listener| axum::serve(listener, router).into_future(),
            SERVER_NAME,
        ))
    }

    fn lock_serving(&self) -> MutexGuard<'_, Option<ServingThread>> {
        self.serving.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn rewrite_stored_state(
        &self,
        change: impl FnOnce(&mut Value),
    ) -> Result<(), String> {
        self.stop()?;
        let state_path = self.data_directory.path().join(STATE_FILE_NAME);
        let stored_bytes = fs::read(&state_path).map_err(describe)?;
        let mut state: Value =
            serde_json::from_slice(&stored_bytes).map_err(describe)?;
        change(&mut state);
        fs::write(&state_path, state.to_string()).map_err(describe)?;
        self.start_again()
    }

    pub fn recorded_requests(&self) -> Vec<RecordedRequest> {
        lock_recording(&self.recording).clone()
    }

    pub fn read_setup_code(&self) -> Result<String, String> {
        read_setup_code_in(self.data_directory.path())
    }

    pub fn read_stored_state(&self) -> Result<String, String> {
        let mut stored_text = String::new();
        for entry in
            fs::read_dir(self.data_directory.path()).map_err(describe)?
        {
            let entry_path = entry.map_err(describe)?.path();
            if entry_path.is_file() {
                let stored_bytes = fs::read(entry_path).map_err(describe)?;
                stored_text.push_str(&String::from_utf8_lossy(&stored_bytes));
            }
        }
        Ok(stored_text)
    }
}

fn lock_recording(
    recording: &Recording,
) -> MutexGuard<'_, Vec<RecordedRequest>> {
    recording.lock().unwrap_or_else(PoisonError::into_inner)
}

async fn record_request(
    State(recording): State<Recording>,
    request: Request,
    next: Next,
) -> Response {
    let (parts, body) = request.into_parts();
    let body_bytes =
        to_bytes(body, REQUEST_BODY_LIMIT).await.unwrap_or_default();
    let method = parts.method.to_string();
    let path = parts
        .uri
        .path_and_query()
        .map_or_else(String::new, ToString::to_string);

    let forwarded = Request::from_parts(parts, Body::from(body_bytes.clone()));
    let response = next.run(forwarded).await;

    lock_recording(&recording).push(RecordedRequest {
        method,
        path,
        body: body_bytes.to_vec(),
        status: response.status().as_u16(),
        answered_at: Instant::now(),
    });
    response
}
