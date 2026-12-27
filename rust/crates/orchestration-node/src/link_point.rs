use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use orchestration_core::peer_address::PeerAddress;
use orchestration_p2p::endpoint_keys::EndpointKeys;
use orchestration_p2p::endpoint_secret::EndpointSecret;
use orchestration_p2p::front_door::FrontDoor;
use orchestration_p2p::peer_connection::PeerConnection;
use orchestration_p2p::peer_endpoint::PeerEndpoint;
use orchestration_p2p::peer_error::PeerError;
use orchestration_p2p::peer_link::PeerLink;
use orchestration_p2p::service_endpoint::APP_SERVER_PROTOCOL_NAME;

use crate::link_logging::{PEERS_NOT_KNOWN, log_link_failure};

#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct KnownPeers {
    servers: Vec<PeerAddress>,
    devices: Vec<PeerAddress>,
}

#[derive(Debug)]
pub struct LinkPoint {
    front_door: FrontDoor,
    keys: EndpointKeys,
    endpoint: Arc<PeerEndpoint>,
    known_peers: Mutex<KnownPeers>,
}

impl LinkPoint {
    pub fn open(
        front_door: &FrontDoor,
        secret: &EndpointSecret,
    ) -> Result<Self, PeerError> {
        let endpoint = PeerEndpoint::open(front_door, secret)?;
        Ok(Self {
            front_door: front_door.clone(),
            keys: EndpointKeys::from_secret(secret),
            endpoint: Arc::new(endpoint),
            known_peers: Mutex::default(),
        })
    }

    #[must_use]
    pub fn address(&self) -> PeerAddress {
        self.keys.address_at(self.front_door.own_places())
    }

    #[must_use]
    pub fn endpoint(&self) -> Arc<PeerEndpoint> {
        Arc::clone(&self.endpoint)
    }

    pub(crate) fn front_door(&self) -> &FrontDoor {
        &self.front_door
    }

    pub fn know_servers(&self, servers: Vec<PeerAddress>) {
        self.change_known_peers(|known| known.servers = servers);
    }

    pub fn know_devices(&self, devices: Vec<PeerAddress>) {
        self.change_known_peers(|known| known.devices = devices);
    }

    pub async fn call_server(
        &self,
        server: &PeerAddress,
    ) -> Result<PeerConnection, PeerError> {
        self.change_known_peers(|known| {
            note_address(&mut known.servers, server);
        });
        self.endpoint
            .connect_to_service(server, APP_SERVER_PROTOCOL_NAME)
            .await
    }

    pub async fn call_device(
        &self,
        device: &PeerAddress,
    ) -> Result<PeerLink, PeerError> {
        self.change_known_peers(|known| {
            note_address(&mut known.devices, device);
        });
        self.endpoint.connect(device).await
    }

    pub async fn close(&self) {
        self.endpoint.close().await;
    }

    fn change_known_peers(&self, change: impl FnOnce(&mut KnownPeers)) {
        let mut known_peers = self.lock_known_peers();
        let previously_known = known_peers.clone();
        change(&mut known_peers);
        if *known_peers != previously_known {
            self.admit_only(&known_peers);
        }
    }

    fn admit_only(&self, known_peers: &KnownPeers) {
        let KnownPeers { servers, devices } = known_peers;
        let peers = [servers.as_slice(), devices.as_slice()].concat();
        if let Err(problem) = self.endpoint.know_only(&peers) {
            log_link_failure(PEERS_NOT_KNOWN, &problem);
        }
    }

    fn lock_known_peers(&self) -> MutexGuard<'_, KnownPeers> {
        self.known_peers
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }
}

fn note_address(known: &mut Vec<PeerAddress>, noted: &PeerAddress) {
    if known.contains(noted) {
        return;
    }
    known.retain(|peer| peer.endpoint_public_key != noted.endpoint_public_key);
    known.push(noted.clone());
}
