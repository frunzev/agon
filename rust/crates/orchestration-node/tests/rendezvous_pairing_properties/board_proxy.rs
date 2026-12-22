use std::future::IntoFuture;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use axum::Router;
use axum::extract::State;
use axum::http::{Method, StatusCode, Uri};
use orchestration_p2p::record_board::PUBLIC_RECORD_BOARD;
use serde_json::{Value, json};
use tempfile::TempDir;
use tokio::net::TcpListener;
use tokio::runtime::Runtime;
use url::Url;

use crate::rendezvous_pairing_properties::command_device::CommandDevice;
use crate::support::local_app_server::create_account_command;
use crate::support::node_process::{NodeProcess, ProcessSetup};
use crate::support::runner_access::test_runtime;
use crate::support::test_device::describe;

const LOOPBACK_ADDRESS: &str = "127.0.0.1:0";
const ADDRESS_SCHEME: &str = "http://";
const LOCAL_RELAY_ADDRESS: &str = "http://127.0.0.1:9";
const UNPROXIED_HOST: &str = "127.0.0.1";
const PROXY_CANARY_SERVER: &str = "http://localhost:9";
const PROXY_CANARY_LINE: &str = "http://localhost:9/";
const PROXY_CANARY_SETUP_CODE: &str = "000000";
const PROXY_VARIABLES: [&str; 6] = [
    "HTTPS_PROXY",
    "https_proxy",
    "HTTP_PROXY",
    "http_proxy",
    "ALL_PROXY",
    "all_proxy",
];
const BYPASS_VARIABLES: [&str; 2] = ["NO_PROXY", "no_proxy"];

type RequestLines = Arc<Mutex<Vec<String>>>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TunnelAnswer {
    Refusal,
    Silence,
}

#[derive(Clone, Debug)]
struct ProxyState {
    request_lines: RequestLines,
    tunnel_answer: TunnelAnswer,
}

#[derive(Debug)]
pub struct BoardProxy {
    address: String,
    request_lines: RequestLines,
    _serving_runtime: Runtime,
}

#[derive(Debug)]
pub struct ProxiedNode {
    process: NodeProcess,
    _data_directory: TempDir,
}

impl BoardProxy {
    pub fn start(tunnel_answer: TunnelAnswer) -> Result<Self, String> {
        let runtime = test_runtime()?;
        let listener = runtime
            .block_on(TcpListener::bind(LOOPBACK_ADDRESS))
            .map_err(describe)?;
        let local_address = listener.local_addr().map_err(describe)?;
        let request_lines = RequestLines::default();
        let proxy_state = ProxyState {
            request_lines: Arc::clone(&request_lines),
            tunnel_answer,
        };
        let router = Router::new()
            .fallback(record_and_answer)
            .with_state(proxy_state);
        runtime.spawn(axum::serve(listener, router).into_future());
        Ok(Self {
            address: format!("{ADDRESS_SCHEME}{local_address}"),
            request_lines,
            _serving_runtime: runtime,
        })
    }

    pub fn count_board_tunnels(&self) -> Result<usize, String> {
        let board_line = describe_board_tunnel()?;
        let request_lines = lock_request_lines(&self.request_lines);
        let mut tunnel_count = 0;
        for request_line in request_lines.iter() {
            if *request_line == board_line {
                tunnel_count += 1;
            }
        }
        Ok(tunnel_count)
    }

    fn has_seen(&self, expected_line: &str) -> bool {
        let request_lines = lock_request_lines(&self.request_lines);
        request_lines
            .iter()
            .any(|line| line.contains(expected_line))
    }
}

impl ProxiedNode {
    pub fn start(proxy: &impl AsRef<BoardProxy>) -> Result<Self, String> {
        let proxy = proxy.as_ref();
        let data_directory = TempDir::new().map_err(describe)?;
        let configuration = json!({
            "data_directory": data_directory.path(),
            "identity_store": "file",
            "peer_relay": { "custom": LOCAL_RELAY_ADDRESS },
            "runner": "off",
        });
        let mut environment = Vec::new();
        for variable in PROXY_VARIABLES {
            environment.push((variable, proxy.address.clone()));
        }
        for variable in BYPASS_VARIABLES {
            environment.push((variable, UNPROXIED_HOST.to_owned()));
        }
        let process = NodeProcess::start(&ProcessSetup {
            configuration: &configuration,
            environment: &environment,
        })?;
        let node = Self {
            process,
            _data_directory: data_directory,
        };
        node.confirm_proxy_use(proxy)?;
        Ok(node)
    }

    fn confirm_proxy_use(&self, proxy: &BoardProxy) -> Result<(), String> {
        let canary_command = create_account_command(
            PROXY_CANARY_SERVER,
            PROXY_CANARY_SETUP_CODE,
        );
        let canary_account = self.process.run(&canary_command);
        if canary_account.is_ok() || !proxy.has_seen(PROXY_CANARY_LINE) {
            return Err(format!(
                "the node ignores the proxy, so the board stays untouched: \
                 {canary_account:?}"
            ));
        }
        Ok(())
    }
}

impl CommandDevice for ProxiedNode {
    fn run(&self, command: &Value) -> Result<Value, String> {
        self.process.run(command)
    }
}

fn describe_board_tunnel() -> Result<String, String> {
    let board_address = Url::parse(PUBLIC_RECORD_BOARD).map_err(describe)?;
    let board_host =
        board_address.host_str().ok_or("the board has no host")?;
    let board_port = board_address
        .port_or_known_default()
        .ok_or("the board has no port")?;
    Ok(format!("{} {board_host}:{board_port}", Method::CONNECT))
}

async fn record_and_answer(
    State(proxy_state): State<ProxyState>,
    method: Method,
    uri: Uri,
) -> StatusCode {
    let request_line = format!("{method} {uri}");
    lock_request_lines(&proxy_state.request_lines).push(request_line);
    let is_silenced_tunnel = method == Method::CONNECT
        && proxy_state.tunnel_answer == TunnelAnswer::Silence;
    if is_silenced_tunnel {
        return std::future::pending().await;
    }
    StatusCode::FORBIDDEN
}

fn lock_request_lines(
    request_lines: &RequestLines,
) -> MutexGuard<'_, Vec<String>> {
    request_lines.lock().unwrap_or_else(PoisonError::into_inner)
}
