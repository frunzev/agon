use std::fs;
use std::path::Path;

use crate::devices::shared::{
    APP_SERVER_PROTOCOL_NAME, EndpointKeys, FileIdentityStore, FrontDoor,
    IdentityStore, IdentityStoreError, NodeError, PeerAddress, PeerConnection,
    PeerError, PeerSecret, ServiceEndpoint, generate_peer_secret,
};

const SERVER_IDENTITY_FILE_NAME: &str = "server-identity.key";

#[derive(Debug)]
pub struct HostedEndpoint {
    front_door: FrontDoor,
    keys: EndpointKeys,
    endpoint: ServiceEndpoint,
}

impl HostedEndpoint {
    pub(crate) fn open(
        front_door: &FrontDoor,
        server_directory: &Path,
    ) -> Result<Self, NodeError> {
        let peer_secret = find_or_create_server_secret(server_directory)?;
        let protocols = vec![APP_SERVER_PROTOCOL_NAME.to_vec()];
        let endpoint =
            ServiceEndpoint::open(front_door, &peer_secret, protocols)?;
        Ok(Self {
            front_door: front_door.clone(),
            keys: EndpointKeys::from_secret(&peer_secret),
            endpoint,
        })
    }

    pub(crate) fn address(&self) -> PeerAddress {
        self.keys.address_at(self.front_door.own_places())
    }

    pub(crate) fn front_door(&self) -> &FrontDoor {
        &self.front_door
    }

    pub(crate) fn know_only(
        &self,
        callers: &[PeerAddress],
    ) -> Result<(), PeerError> {
        self.endpoint.know_only(callers)
    }

    pub(super) async fn accept(&self) -> Result<PeerConnection, PeerError> {
        self.endpoint.accept().await
    }

    pub(crate) async fn close(&self) {
        self.endpoint.close().await;
    }
}

fn find_or_create_server_secret(
    server_directory: &Path,
) -> Result<PeerSecret, NodeError> {
    fs::create_dir_all(server_directory)?;
    let identity_path = server_directory.join(SERVER_IDENTITY_FILE_NAME);
    let secret_store = FileIdentityStore::new(identity_path);
    let loaded_secret = secret_store
        .load_peer_secret()
        .map_err(describe_unreadable_secret)?;
    if let Some(peer_secret) = loaded_secret {
        return Ok(peer_secret);
    }
    let peer_secret = generate_peer_secret()?;
    secret_store.save_peer_secret(&peer_secret)?;
    Ok(peer_secret)
}

fn describe_unreadable_secret(problem: IdentityStoreError) -> NodeError {
    if matches!(problem, IdentityStoreError::DamagedPeerSecret) {
        return NodeError::HostedServerDamaged(problem.to_string());
    }
    NodeError::IdentityStore(problem)
}
