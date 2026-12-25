use std::future::IntoFuture;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use axum::Router;
use axum::extract::{Request, State};
use axum::http::{Method, StatusCode};
use hyper_util::rt::TokioIo;
use orchestration_p2p::record_board::PUBLIC_RECORD_BOARD;
use serde_json::{Value, json};
use tempfile::TempDir;
use tokio::io::copy_bidirectional;
use tokio::net::{TcpListener, TcpStream};
use tokio::runtime::Runtime;
use tokio::task::JoinSet;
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
type SharedAnswer = Arc<Mutex<TunnelAnswer>>;
type OpenTunnels = Arc<Mutex<JoinSet<()>>>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TunnelAnswer {
    Passage,
    Refusal,
    Silence,
}

#[derive(Clone, Debug)]
struct ProxyState {
    request_lines: RequestLines,
    tunnel_answer: SharedAnswer,
    open_tunnels: OpenTunnels,
}

#[derive(Debug)]
pub struct BoardProxy {
    address: String,
    state: ProxyState,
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
        let state = ProxyState {
            request_lines: RequestLines::default(),
            tunnel_answer: Arc::new(Mutex::new(tunnel_answer)),
            open_tunnels: OpenTunnels::default(),
        };
        let router = Router::new()
            .fallback(record_and_answer)
            .with_state(state.clone());
        runtime.spawn(axum::serve(listener, router).into_future());
        Ok(Self {
            address: format!("{ADDRESS_SCHEME}{local_address}"),
            state,
            _serving_runtime: runtime,
        })
    }

    pub fn cut_tunnels(&self) {
        *lock_shared(&self.state.tunnel_answer) = TunnelAnswer::Refusal;
        lock_shared(&self.state.open_tunnels).abort_all();
    }

    pub fn count_board_tunnels(&self) -> Result<usize, String> {
        let board_line = describe_board_tunnel()?;
        let request_lines = lock_shared(&self.state.request_lines);
        let mut tunnel_count = 0;
        for request_line in request_lines.iter() {
            if *request_line == board_line {
                tunnel_count += 1;
            }
        }
        Ok(tunnel_count)
    }

    fn has_seen(&self, expected_line: &str) -> bool {
        let request_lines = lock_shared(&self.state.request_lines);
        request_lines
            .iter()
            .any(|line| line.contains(expected_line))
    }
}

impl AsRef<BoardProxy> for BoardProxy {
    fn as_ref(&self) -> &BoardProxy {
        self
    }
}

impl ProxiedNode {
    pub fn start(proxy: &impl AsRef<BoardProxy>) -> Result<Self, String> {
        let proxy = proxy.as_ref();
        let data_directory = TempDir::new().map_err(describe)?;
        let configuration = json!({
            "data_directory": data_directory.path(),
            "machine_identity": { "named": data_directory.path() },
            "identity_store": "hardware_or_file",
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
    request: Request,
) -> StatusCode {
    let request_line = format!("{} {}", request.method(), request.uri());
    let is_board_tunnel =
        describe_board_tunnel().as_ref() == Ok(&request_line);
    lock_shared(&proxy_state.request_lines).push(request_line);
    if request.method() != Method::CONNECT {
        return StatusCode::FORBIDDEN;
    }
    let tunnel_answer = *lock_shared(&proxy_state.tunnel_answer);
    match tunnel_answer {
        TunnelAnswer::Passage if is_board_tunnel => {
            lock_shared(&proxy_state.open_tunnels)
                .spawn(carry_tunnel(request));
            StatusCode::OK
        }
        TunnelAnswer::Passage | TunnelAnswer::Refusal => StatusCode::FORBIDDEN,
        TunnelAnswer::Silence => std::future::pending().await,
    }
}

async fn carry_tunnel(request: Request) {
    let far_address = request.uri().to_string();
    let Ok(mut far_side) = TcpStream::connect(far_address).await else {
        return;
    };
    let Ok(near_side) = hyper::upgrade::on(request).await else {
        return;
    };
    let mut near_side = TokioIo::new(near_side);
    let _carried = copy_bidirectional(&mut near_side, &mut far_side).await;
}

fn lock_shared<Shared>(shared: &Mutex<Shared>) -> MutexGuard<'_, Shared> {
    shared.lock().unwrap_or_else(PoisonError::into_inner)
}
