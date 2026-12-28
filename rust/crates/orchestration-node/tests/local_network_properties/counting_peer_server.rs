use std::path::Path;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use orchestration_core::peer_address::PeerAddress;
use orchestration_node::link_network::reopen_front_door;
use orchestration_node::node_configuration::LinkNetworkChoice;
use orchestration_node::server_address::ServerAddress;
use orchestration_p2p::endpoint_keys::EndpointKeys;
use orchestration_p2p::endpoint_secret::EndpointSecret;
use orchestration_p2p::front_door::FrontDoor;
use orchestration_p2p::peer_connection::{PeerConnection, PeerStream};
use orchestration_p2p::peer_error::PeerError;
use orchestration_p2p::service_endpoint::{
    APP_SERVER_PROTOCOL_NAME, ServiceEndpoint,
};
use orchestration_p2p::surroundings::NetworkReach;
use orchestration_p2p::visitor_secret::derive_visitor_secret;
use orchestration_security::pairing::PairingCode;
use orchestration_security::peer_addresses::generate_peer_secret;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::runtime::Runtime;

use crate::local_network_properties::planned_answers::PlannedAnswers;
use crate::support::link_points::open_own_door;
use crate::support::runner_access::test_runtime;
use crate::support::saved_peer_secret::load_saved_peer_secret;
use crate::support::test_device::describe;

const HOSTED_SERVER_DIRECTORY: &str = "hosted-app-server";
const SERVER_SECRET_FILE_NAME: &str = "server-identity.key";
const LINK_PORT_FILE_NAME: &str = "link-port.json";
const READ_BUFFER_LENGTH: usize = 1024;
const HEAD_END: &str = "\r\n\r\n";
const CONTENT_LENGTH_PREFIX: &str = "content-length:";
const REFUSAL_ANSWER: &[u8] =
    b"HTTP/1.1 404 Not Found\r\ncontent-length: 0\r\n\r\n";
const CODE_GROUP_SEPARATOR: &str = "-";

type ReceivedConnections = Arc<Mutex<Vec<Vec<u8>>>>;

#[derive(Debug)]
pub struct CountingPeerServer {
    runtime: Runtime,
    front_door: FrontDoor,
    keys: EndpointKeys,
    endpoint: Arc<ServiceEndpoint>,
    received_connections: ReceivedConnections,
}

impl CountingPeerServer {
    pub fn start() -> Result<Self, String> {
        Self::start_answering(REFUSAL_ANSWER)
    }

    pub fn start_answering(answer: &'static [u8]) -> Result<Self, String> {
        let secret = generate_peer_secret().map_err(describe)?;
        let runtime = test_runtime()?;
        let front_door = {
            let _entered = runtime.enter();
            open_own_door().map_err(describe)?
        };
        let answers = PlannedAnswers::same_for_all(answer);
        Self::serve(runtime, front_door, &secret, answers)
    }

    pub fn impersonate(host_directory: &Path) -> Result<Self, String> {
        let answers = PlannedAnswers::same_for_all(REFUSAL_ANSWER);
        Self::impersonate_answering(host_directory, answers)
    }

    pub fn impersonate_answering(
        host_directory: &Path,
        answers: PlannedAnswers,
    ) -> Result<Self, String> {
        let server_directory = host_directory.join(HOSTED_SERVER_DIRECTORY);
        let secret_path = server_directory.join(SERVER_SECRET_FILE_NAME);
        let secret = load_saved_peer_secret(&secret_path)?;
        let port_path = host_directory.join(LINK_PORT_FILE_NAME);
        let runtime = test_runtime()?;
        let front_door = {
            let _entered = runtime.enter();
            reopen_front_door(
                LinkNetworkChoice::ThisComputer,
                &port_path,
                NetworkReach::AnyNetwork,
            )
            .map_err(describe)?
        };
        Self::serve(runtime, front_door, &secret, answers)
    }

    fn serve(
        runtime: Runtime,
        front_door: FrontDoor,
        secret: &EndpointSecret,
        answers: PlannedAnswers,
    ) -> Result<Self, String> {
        let protocols = vec![APP_SERVER_PROTOCOL_NAME.to_vec()];
        let endpoint = {
            let _entered = runtime.enter();
            ServiceEndpoint::open(&front_door, secret, protocols)
                .map_err(describe)?
        };
        let endpoint = Arc::new(endpoint);
        let received_connections = ReceivedConnections::default();
        let accepting = accept_and_refuse(
            Arc::clone(&endpoint),
            Arc::clone(&received_connections),
            answers,
        );
        runtime.spawn(accepting);
        Ok(Self {
            runtime,
            front_door,
            keys: EndpointKeys::from_secret(secret),
            endpoint,
            received_connections,
        })
    }

    pub fn know_caller(&self, secret: &EndpointSecret) -> Result<(), String> {
        let caller = EndpointKeys::from_secret(secret).address_at(Vec::new());
        self.endpoint.know_only(&[caller]).map_err(describe)
    }

    pub fn expect_visitor(&self, code: &str) -> Result<(), String> {
        let code = PairingCode::try_from(code.to_owned()).map_err(describe)?;
        let secret = derive_visitor_secret(&code, &self.peer_address());
        self.know_caller(&secret)
    }

    pub fn peer_address(&self) -> PeerAddress {
        self.keys.address_at(self.front_door.own_places())
    }

    pub fn announced_address(&self) -> String {
        let address = ServerAddress::Peer(self.peer_address());
        address.without_direct_addresses().to_string()
    }

    pub fn port(&self) -> u16 {
        self.front_door.place().port()
    }

    pub fn count_connections(&self) -> usize {
        lock_received(&self.received_connections).len()
    }

    pub fn count_requests(&self) -> usize {
        let mut count = 0;
        for received_bytes in lock_received(&self.received_connections).iter()
        {
            let received_text = String::from_utf8_lossy(received_bytes);
            count += received_text.matches(HEAD_END).count();
        }
        count
    }

    pub fn count_connections_with_code(&self, code: &str) -> usize {
        let wire_code = code.replace(CODE_GROUP_SEPARATOR, "");
        let mut count = 0;
        for received_bytes in lock_received(&self.received_connections).iter()
        {
            let received_text = String::from_utf8_lossy(received_bytes);
            if received_text.contains(&wire_code) {
                count += 1;
            }
        }
        count
    }
}

impl Drop for CountingPeerServer {
    fn drop(&mut self) {
        self.runtime.block_on(self.endpoint.close());
    }
}

fn lock_received(
    received_connections: &ReceivedConnections,
) -> MutexGuard<'_, Vec<Vec<u8>>> {
    received_connections
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
}

async fn accept_and_refuse(
    endpoint: Arc<ServiceEndpoint>,
    received_connections: ReceivedConnections,
    answers: PlannedAnswers,
) {
    loop {
        match endpoint.accept().await {
            Ok(connection) => {
                let received = Arc::clone(&received_connections);
                tokio::spawn(record_connection(
                    connection,
                    received,
                    answers.clone(),
                ));
            }
            Err(PeerError::EndpointClosed) => return,
            Err(_) => {}
        }
    }
}

fn open_connection_record(
    received_connections: &ReceivedConnections,
) -> usize {
    let mut received = lock_received(received_connections);
    received.push(Vec::new());
    received.len() - 1
}

fn keep_received_bytes(
    received_connections: &ReceivedConnections,
    connection_number: usize,
    received_bytes: &[u8],
) {
    let mut received = lock_received(received_connections);
    if let Some(connection_bytes) = received.get_mut(connection_number) {
        connection_bytes.extend_from_slice(received_bytes);
    }
}

async fn record_connection(
    connection: PeerConnection,
    received_connections: ReceivedConnections,
    answers: PlannedAnswers,
) {
    let connection_number = open_connection_record(&received_connections);
    while let Ok(stream) = connection.accept_stream().await {
        refuse_request(
            stream,
            &received_connections,
            connection_number,
            &answers,
        )
        .await;
    }
}

async fn refuse_request(
    mut stream: PeerStream,
    received_connections: &ReceivedConnections,
    connection_number: usize,
    answers: &PlannedAnswers,
) {
    let mut request_bytes = Vec::new();
    let mut buffer = [0_u8; READ_BUFFER_LENGTH];
    while !is_request_complete(&request_bytes) {
        let Ok(read_length) = stream.read(&mut buffer).await else {
            return;
        };
        if read_length == 0 {
            return;
        }
        let received_bytes = &buffer[..read_length];
        request_bytes.extend_from_slice(received_bytes);
        keep_received_bytes(
            received_connections,
            connection_number,
            received_bytes,
        );
    }
    let answer = answers.choose_for(&request_bytes);
    let _refused = stream.write_all(&answer).await;
    let _finished = stream.shutdown().await;
}

fn is_request_complete(request_bytes: &[u8]) -> bool {
    let request_text = String::from_utf8_lossy(request_bytes);
    let Some(head_length) = request_text.find(HEAD_END) else {
        return false;
    };
    let body_length = read_content_length(&request_text[..head_length]);
    request_bytes.len() >= head_length + HEAD_END.len() + body_length
}

fn read_content_length(request_head: &str) -> usize {
    for header_line in request_head.lines() {
        let lowered_line = header_line.to_ascii_lowercase();
        if let Some(length_text) =
            lowered_line.strip_prefix(CONTENT_LENGTH_PREFIX)
        {
            return length_text.trim().parse().unwrap_or_default();
        }
    }
    0
}
