use std::sync::{Arc, Mutex, OnceLock, PoisonError};
use std::time::Duration;

use chrono::Utc;
use orchestration_api::accounts::PublishPeerAddressRequest;
use orchestration_api::work::HeartbeatRequest;
use orchestration_core::peer_address::PeerAddress;
use orchestration_node::link_point::LinkPoint;
use orchestration_node::live_link_messages::{
    ClientMessage, FileRequest, RunnerMessage, decode_link_message,
    encode_link_message,
};
use orchestration_node::node_error::NodeError;
use orchestration_node::server_address::ServerAddress;
use orchestration_node::server_client::{PeerDialer, ServerClient};
use orchestration_p2p::endpoint_secret::EndpointSecret;
use orchestration_p2p::peer_error::PeerError;
use orchestration_p2p::peer_link::PeerLink;
use orchestration_security::identity::DeviceIdentity;
use orchestration_security::peer_addresses::sign_peer_address;
use serde_json::{Value, json};
use tokio::runtime::Runtime;
use tokio::time::sleep;

use crate::revocation_and_repository_properties::fake_peer_answers::{
    CONFUSED_ADDRESS, answer_file_request,
};
use crate::runner_launch_properties::launch_desk::wait_for_own_address;
use crate::support::command_builders::{PreparedWorkspace, prepare_workspace};
use crate::support::link_points::open_point;
use crate::support::runner_access::{sample_heartbeat, test_runtime};
use crate::support::test_device::{TestDevice, describe};
use crate::support::two_nodes::{RunnerJoin, pair_runner};

type AskedRequests = Arc<Mutex<Vec<FileRequest>>>;

const RUNNER_NAME: &str = "fake-runner";
const HEARTBEAT_PAUSE: Duration = Duration::from_secs(10);
const CLOSED_BEFORE_ASKING: &str = "the client closed the link";
const NOT_A_FILE_QUESTION: &str = "the client asked no file question";
const FAILED_ANSWER_START: &str = "the fake runner peer could not answer: ";
const FAILED_HEARTBEAT_START: &str = "the fake runner heartbeat failed: ";

static SHARED_PEER: OnceLock<Result<FakeRunnerPeer, String>> = OnceLock::new();

#[derive(Debug)]
pub struct FakeRunnerPeer {
    pub prepared: PreparedWorkspace,
    pub device_id: String,
    asked_requests: AskedRequests,
    _runtime: Runtime,
}

#[derive(Debug)]
pub struct CountedReply {
    pub reply: Result<Value, String>,
    pub new_requests: usize,
}

#[derive(Debug)]
struct PairedRunner {
    device_id: String,
    identity: Arc<DeviceIdentity>,
    peer_secret: EndpointSecret,
}

pub fn shared_fake_runner_peer() -> Result<&'static FakeRunnerPeer, String> {
    let peer = SHARED_PEER.get_or_init(start_fake_runner_peer);
    peer.as_ref().map_err(Clone::clone)
}

impl FakeRunnerPeer {
    pub fn ask_counting(&self, command: &Value, branch: &str) -> CountedReply {
        let requests_before = self.count_requests_on_branch(branch);
        let reply = self.prepared.device.run(command);
        let requests_after = self.count_requests_on_branch(branch);
        CountedReply {
            reply,
            new_requests: requests_after - requests_before,
        }
    }

    fn count_requests_on_branch(&self, branch: &str) -> usize {
        let asked = self
            .asked_requests
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        let mut count = 0;
        for request in asked.iter() {
            let asked_branch = match request {
                FileRequest::ListBranches { .. } => continue,
                FileRequest::ListFolder { branch, .. }
                | FileRequest::ReadFile { branch, .. } => branch,
            };
            if asked_branch == branch {
                count += 1;
            }
        }
        count
    }
}

fn start_fake_runner_peer() -> Result<FakeRunnerPeer, String> {
    let prepared = prepare_workspace()?;
    add_confused_repository(&prepared)?;
    let paired = pair_a_runner(&prepared)?;
    let runtime = test_runtime()?;
    let client_address = wait_for_own_address(&prepared.device)?;
    let peer = {
        let _entered = runtime.enter();
        open_point(&paired.peer_secret).map_err(describe)?
    };
    peer.know_devices(vec![client_address]);
    let server = connect_to_server(&prepared)?;
    runtime
        .block_on(announce_runner(&server, &paired.identity, &peer.address()))
        .map_err(describe)?;

    let asked_requests = AskedRequests::default();
    runtime.spawn(keep_heartbeating(server, paired.identity));
    runtime.spawn(answer_every_link(peer, Arc::clone(&asked_requests)));
    Ok(FakeRunnerPeer {
        prepared,
        device_id: paired.device_id,
        asked_requests,
        _runtime: runtime,
    })
}

fn connect_to_server(
    prepared: &PreparedWorkspace,
) -> Result<ServerClient, String> {
    let server_address =
        ServerAddress::parse(&prepared.server.address).map_err(describe)?;
    let dialer = Arc::new(PeerDialer::default());
    ServerClient::connect(&server_address, &dialer).map_err(describe)
}

fn add_confused_repository(
    prepared: &PreparedWorkspace,
) -> Result<(), String> {
    prepared.device.run(&json!({
        "command": "create_repository",
        "project_id": prepared.project_id,
        "repository": {
            "address": CONFUSED_ADDRESS,
            "default_branch": "main",
            "agent_access": "read_only",
        },
    }))?;
    Ok(())
}

fn pair_a_runner(
    prepared: &PreparedWorkspace,
) -> Result<PairedRunner, String> {
    let joining = TestDevice::start()?;
    let device_id = pair_runner(RunnerJoin {
        server_address: &prepared.server.address,
        client: &prepared.device,
        run_on_runner: &|command| joining.run(command),
        workspace_id: &prepared.workspace_id,
        device_name: RUNNER_NAME,
    })?;
    let identity = joining.load_identity()?;
    let peer_secret = joining.load_peer_secret()?;
    drop(joining.stop());
    Ok(PairedRunner {
        device_id,
        identity,
        peer_secret,
    })
}

async fn report_every_copy(
    server: &ServerClient,
    identity: &Arc<DeviceIdentity>,
) -> Result<(), NodeError> {
    let client = server.signed(identity);
    let projects = client.list_projects().await?;
    let repositories = projects.iter().flat_map(|held| &held.repositories);
    let heartbeat = HeartbeatRequest {
        cached_repositories: repositories
            .map(|repository| repository.address.clone())
            .collect(),
        ..sample_heartbeat()
    };
    client.send_heartbeat(&heartbeat).await?;
    Ok(())
}

async fn announce_runner(
    server: &ServerClient,
    identity: &Arc<DeviceIdentity>,
    address: &PeerAddress,
) -> Result<(), NodeError> {
    let request = PublishPeerAddressRequest {
        address: sign_peer_address(identity, address, Utc::now()),
        machine_fingerprint: None,
    };
    server
        .signed(identity)
        .publish_peer_address(&request)
        .await?;
    report_every_copy(server, identity).await
}

async fn keep_heartbeating(
    server: ServerClient,
    identity: Arc<DeviceIdentity>,
) {
    loop {
        sleep(HEARTBEAT_PAUSE).await;
        if let Err(problem) = report_every_copy(&server, &identity).await {
            eprintln!("{FAILED_HEARTBEAT_START}{problem}");
        }
    }
}

async fn answer_every_link(peer: LinkPoint, asked: AskedRequests) {
    let endpoint = peer.endpoint();
    loop {
        match endpoint.accept().await {
            Ok(link) => {
                tokio::spawn(answer_one_link(link, Arc::clone(&asked)));
            }
            Err(PeerError::EndpointClosed) => return,
            Err(problem) => eprintln!("{FAILED_ANSWER_START}{problem}"),
        }
    }
}

async fn answer_one_link(link: PeerLink, asked: AskedRequests) {
    if let Err(problem) = exchange_one_answer(link, &asked).await {
        eprintln!("{FAILED_ANSWER_START}{problem}");
    }
}

async fn exchange_one_answer(
    link: PeerLink,
    asked: &AskedRequests,
) -> Result<(), String> {
    let PeerLink {
        mut sender,
        mut receiver,
    } = link;
    let frame = receiver.receive_frame().await.map_err(describe)?;
    let frame = frame.ok_or(CLOSED_BEFORE_ASKING)?;
    let message: ClientMessage =
        decode_link_message(&frame).map_err(describe)?;
    let ClientMessage::Browse { request } = message else {
        return Err(NOT_A_FILE_QUESTION.to_owned());
    };
    let answer = answer_file_request(&request);
    asked
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .push(request);
    let reply = RunnerMessage::Answered { answer };
    let reply_frame = encode_link_message(&reply).map_err(describe)?;
    sender.send_frame(&reply_frame).await.map_err(describe)?;
    sender.close().await.map_err(describe)
}
