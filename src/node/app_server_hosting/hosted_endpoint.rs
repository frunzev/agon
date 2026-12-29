use std::fs;
use std::path::Path;

use orchestration_core::peer_address::PeerAddress;
use orchestration_p2p::endpoint_keys::EndpointKeys;
use orchestration_p2p::front_door::FrontDoor;
use orchestration_p2p::peer_connection::PeerConnection;
use orchestration_p2p::peer_error::PeerError;
use orchestration_p2p::service_endpoint::{
    APP_SERVER_PROTOCOL_NAME, ServiceEndpoint,
};
use orchestration_security::peer_addresses::{
    PeerSecret, generate_peer_secret,
};

use crate::identity_store::{
    FileIdentityStore, IdentityStore, IdentityStoreError,
};
use crate::node_error::NodeError;

const SERVER_IDENTITY_FILE_NAME: &str = "server-identity.key";

#[derive(Debug)]
pub(crate) struct HostedEndpoint {
    front_door: FrontDoor,
    keys: EndpointKeys,
    endpoint: ServiceEndpoint,
}

impl HostedEndpoint {
    pub(super) fn open(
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

    pub(super) fn front_door(&self) -> &FrontDoor {
        &self.front_door
    }

    pub(super) fn know_only(
        &self,
        callers: &[PeerAddress],
    ) -> Result<(), PeerError> {
        self.endpoint.know_only(callers)
    }

    pub(super) async fn accept(&self) -> Result<PeerConnection, PeerError> {
        self.endpoint.accept().await
    }

    pub(super) async fn close(&self) {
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
