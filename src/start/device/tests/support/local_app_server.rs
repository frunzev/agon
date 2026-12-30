use std::path::Path;
use std::sync::Arc;

use agon_modules::devices::Server;
use agon_shared::clock::Clock;
use serde_json::{Value, json};
use tempfile::TempDir;
use tokio::net::TcpListener;
use tokio::runtime::Runtime;

use crate::support::error_description::describe;
use crate::support::server_opening::{open_server, read_setup_code_in};

const LOOPBACK_ADDRESS: &str = "127.0.0.1:0";
const ADDRESS_SCHEME: &str = "http://";
const SERVING_WORKER_THREADS: usize = 2;
const DEVICE_NAME: &str = "air-laptop";
const DEVICE_ROLE: &str = "client_and_runner";
const WORKSPACE_NAME: &str = "acme";

#[derive(Debug)]
pub struct OpenedServer {
    pub runtime: Runtime,
    pub listener: TcpListener,
    pub address: String,
    pub data_directory: TempDir,
    pub server: Server,
}

pub fn open_on_loopback(
    clock: Arc<dyn Clock>,
) -> Result<OpenedServer, String> {
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(SERVING_WORKER_THREADS)
        .enable_all()
        .build()
        .map_err(describe)?;
    let listener = runtime
        .block_on(TcpListener::bind(LOOPBACK_ADDRESS))
        .map_err(describe)?;
    let local_address = listener.local_addr().map_err(describe)?;
    let address = format!("{ADDRESS_SCHEME}{local_address}");
    let data_directory = TempDir::new().map_err(describe)?;
    let server = open_server(&address, data_directory.path(), clock)?;
    Ok(OpenedServer {
        runtime,
        listener,
        address,
        data_directory,
        server,
    })
}

pub fn create_account_command(
    server_address: &str,
    setup_code: &str,
) -> Value {
    json!({
        "command": "create_account",
        "server_address": server_address,
        "setup_code": setup_code,
        "device_name": DEVICE_NAME,
        "role": DEVICE_ROLE,
        "workspace_name": WORKSPACE_NAME,
    })
}

pub fn build_create_account_command_for(
    server_address: &str,
    data_directory: &Path,
) -> Result<Value, String> {
    let setup_code = read_setup_code_in(data_directory)?;
    Ok(create_account_command(server_address, &setup_code))
}
