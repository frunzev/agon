use std::sync::Arc;
use std::time::Duration;

use orchestration_core::peer_address::PeerAddress;
use orchestration_security::peer_address_check::check_peer_address;
use quinn::{AsyncUdpSocket, Endpoint, TokioRuntime, VarInt};
use tokio::time::timeout;

use crate::door::Door;
use crate::endpoint_keys::EndpointKeys;
use crate::endpoint_secret::EndpointSecret;
use crate::front_door::FrontDoor;
use crate::inner_address::inner_address_of;
use crate::link_encryption::{
    configure_accepting, configure_dialing, configure_endpoint,
};
use crate::peer_connection::PeerConnection;
use crate::peer_error::PeerError;

const UNUSED_NAME: &str = "peer";
const LINKING_LIMIT: Duration = Duration::from_secs(10);
const ENDPOINT_CLOSED_CODE: VarInt = VarInt::from_u32(0);
const ENDPOINT_CLOSED_REASON: &[u8] = b"endpoint closed";

#[derive(Debug)]
pub(crate) struct SecureEndpoint {
    keys: EndpointKeys,
    door: Arc<Door>,
    endpoint: Endpoint,
}

impl SecureEndpoint {
    pub(crate) fn open(
        front_door: &FrontDoor,
        secret: &EndpointSecret,
        accepted_protocols: Vec<Vec<u8>>,
        streams_per_link: u32,
    ) -> Result<Self, PeerError> {
        let keys = EndpointKeys::from_secret(secret);
        let accepting =
            configure_accepting(&keys, accepted_protocols, streams_per_link)?;
        let door = front_door.add_door(EndpointKeys::from_secret(secret))?;
        let socket: Arc<dyn AsyncUdpSocket> = Arc::<Door>::clone(&door);
        let endpoint = Endpoint::new_with_abstract_socket(
            configure_endpoint(),
            Some(accepting),
            socket,
            Arc::new(TokioRuntime),
        )
        .map_err(PeerError::Socket)?;
        Ok(Self {
            keys,
            door,
            endpoint,
        })
    }

    pub(crate) fn quic_endpoint(&self) -> Endpoint {
        self.endpoint.clone()
    }

    pub(crate) fn door(&self) -> Arc<Door> {
        Arc::clone(&self.door)
    }

    pub(crate) fn know_only(
        &self,
        peers: &[PeerAddress],
    ) -> Result<(), PeerError> {
        self.door.know_only(peers)
    }

    pub(crate) async fn connect(
        &self,
        peer: &PeerAddress,
        protocol: &[u8],
    ) -> Result<PeerConnection, PeerError> {
        check_peer_address(peer)?;
        let peer_key = peer.endpoint_public_key;
        let dialing = configure_dialing(&self.keys, peer_key, protocol)?;
        self.door.reach(peer, true).await?;

        let place = inner_address_of(&peer_key);
        let connecting =
            self.endpoint.connect_with(dialing, place, UNUSED_NAME)?;
        let connection = tokio::select! {
            connected = connecting => connected?,
            problem = self.door.search_during_handshake(peer) => {
                return Err(problem);
            }
        };
        PeerConnection::new(connection, Arc::clone(&self.door))
    }

    pub(crate) async fn close(&self) {
        self.door.cut_off_everyone();
        self.endpoint
            .close(ENDPOINT_CLOSED_CODE, ENDPOINT_CLOSED_REASON);
        self.endpoint.wait_idle().await;
        self.door.leave_front_door().await;
    }
}

pub(crate) async fn link_in_time<Linked>(
    linking: impl Future<Output = Result<Linked, PeerError>>,
) -> Result<Linked, PeerError> {
    timeout(LINKING_LIMIT, linking)
        .await
        .unwrap_or(Err(PeerError::Unreachable))
}
