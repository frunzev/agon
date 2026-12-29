use std::sync::{Arc, Mutex, MutexGuard, OnceLock, PoisonError};
use std::time::Duration;

use orchestration_node::identity_store::{FileIdentityStore, IdentityStore};
use orchestration_node::link_point::LinkPoint;
use orchestration_p2p::endpoint_keys::EndpointKeys;
use orchestration_p2p::peer_link::{
    PeerLink, PeerLinkReceiver, PeerLinkSender,
};
use serde_json::{Value, json};
use tempfile::TempDir;
use tokio::runtime::Runtime;

use crate::node_runtime_properties::listening_peer::{
    ListeningPeer, start_listening_peer,
};
use crate::node_runtime_properties::peer_publishing::publish_address_for;
use crate::support::hardware_node::HardwareNode;
use crate::support::paired_nodes::PairedNodes;
use crate::support::runtime_configuration::RUNNER_OFF;
use crate::support::saved_peer_secret::load_saved_peer_secret;
use crate::support::test_device::{describe, read_text};
use crate::support::test_server::TestServer;
use crate::support::waiting::wait_for;

const TERMINAL_LIMIT: Duration = Duration::from_secs(20);
const IDENTITY_FILE_NAME: &str = "device-identity.key";

static SHARED_DESK: OnceLock<Result<Mutex<TerminalDesk>, String>> =
    OnceLock::new();

type SharedScript = Arc<Mutex<TerminalScript>>;

#[derive(Clone, Copy, Debug)]
pub enum LinkEnding {
    StayOpen,
    StopReading,
    BreakOff,
    Close,
}

#[derive(Clone, Debug)]
pub struct TerminalScript {
    pub frames: Vec<Vec<u8>>,
    pub ending: LinkEnding,
}

#[derive(Debug)]
struct HeldLink {
    _sender: PeerLinkSender,
    _receiver: Option<PeerLinkReceiver>,
}

#[derive(Debug)]
pub struct TerminalDesk {
    client: HardwareNode,
    runner_id: String,
    script: SharedScript,
    _server: TestServer,
    _client_data: TempDir,
    _answering_runtime: Runtime,
}

impl TerminalDesk {
    pub fn start() -> Result<Self, String> {
        let PairedNodes {
            server,
            client,
            client_data,
            runner,
            runner_data,
            runner_id,
        } = PairedNodes::start(json!(RUNNER_OFF))?;
        drop(runner);
        let identity_path = runner_data.path().join(IDENTITY_FILE_NAME);
        let runner_store = FileIdentityStore::new(identity_path);
        let runner_identity = runner_store.load_identity();
        let runner_identity = runner_identity
            .map_err(describe)?
            .map(Arc::new)
            .ok_or("the runner has no identity")?;

        let client_identity_path = client_data.path().join(IDENTITY_FILE_NAME);
        let client_secret = load_saved_peer_secret(&client_identity_path)?;
        let client_keys = EndpointKeys::from_secret(&client_secret);

        let ListeningPeer {
            runtime,
            link_point,
        } = start_listening_peer(client_keys.address_at(Vec::new()))?;
        let address = link_point.address();
        publish_address_for(&server.address, &runner_identity, &address)?;
        let script = Arc::new(Mutex::new(TerminalScript {
            frames: Vec::new(),
            ending: LinkEnding::Close,
        }));
        runtime.spawn(answer_every_link(link_point, Arc::clone(&script)));
        Ok(Self {
            client,
            runner_id,
            script,
            _server: server,
            _client_data: client_data,
            _answering_runtime: runtime,
        })
    }

    pub fn open(&self, script: TerminalScript) -> Result<String, String> {
        *lock_script(&self.script) = script;
        let opened = self.client.run(&json!({
            "command": "open_terminal",
            "runner_id": self.runner_id,
            "columns": 80,
            "rows": 24,
        }))?;
        read_text(&opened, "/terminal_id")
    }

    pub fn wait_for_end(&self, terminal_id: &str) -> Result<Value, String> {
        wait_for(TERMINAL_LIMIT, "the terminal to end", || {
            let view = self.read(terminal_id)?;
            Ok((view["is_open"] == false).then_some(view))
        })
    }

    pub fn type_until_end(
        &self,
        terminal_id: &str,
        keys: &str,
    ) -> Result<Value, String> {
        wait_for(TERMINAL_LIMIT, "the typing to fail", || {
            let _is_still_open = self.type_keys(terminal_id, keys);
            let view = self.read(terminal_id)?;
            Ok((view["is_open"] == false).then_some(view))
        })
    }

    fn read(&self, terminal_id: &str) -> Result<Value, String> {
        self.client.run(&json!({
            "command": "read_terminal",
            "terminal_id": terminal_id,
            "seen_version": 0,
        }))
    }

    pub fn type_keys(
        &self,
        terminal_id: &str,
        keys: &str,
    ) -> Result<Value, String> {
        self.client.run(&json!({
            "command": "type_terminal",
            "terminal_id": terminal_id,
            "keys": keys,
        }))
    }
}

pub fn lock_shared_desk() -> Result<MutexGuard<'static, TerminalDesk>, String>
{
    let desk =
        SHARED_DESK.get_or_init(|| TerminalDesk::start().map(Mutex::new));
    let desk = desk.as_ref().map_err(Clone::clone)?;
    Ok(desk.lock().unwrap_or_else(PoisonError::into_inner))
}

fn lock_script(script: &SharedScript) -> MutexGuard<'_, TerminalScript> {
    script.lock().unwrap_or_else(PoisonError::into_inner)
}

async fn answer_every_link(link_point: LinkPoint, script: SharedScript) {
    let endpoint = link_point.endpoint();
    let mut held_links = Vec::new();
    while let Ok(link) = endpoint.accept().await {
        let current_script = lock_script(&script).clone();
        held_links.extend(follow_script(link, current_script).await);
    }
}

async fn follow_script(
    mut link: PeerLink,
    script: TerminalScript,
) -> Option<HeldLink> {
    let _opening = link.receiver.receive_frame().await;
    for frame in script.frames {
        link.sender.send_frame(&frame).await.ok()?;
    }
    match script.ending {
        LinkEnding::StayOpen => Some(HeldLink {
            _sender: link.sender,
            _receiver: Some(link.receiver),
        }),
        LinkEnding::StopReading => Some(HeldLink {
            _sender: link.sender,
            _receiver: None,
        }),
        LinkEnding::BreakOff => {
            let _request = link.receiver.receive_frame().await;
            drop(link.receiver);
            None
        }
        LinkEnding::Close => {
            let _closed = link.sender.close().await;
            None
        }
    }
}
