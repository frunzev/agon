use std::future::ready;

use super::endpoint_secret::EndpointSecret;
use super::front_door::FrontDoor;
use super::peer_connection::PeerConnection;
use super::peer_error::PeerError;
use super::reception::Reception;
use super::secure_endpoint::{SecureEndpoint, link_in_time};
use crate::devices::shared::PeerAddress;

pub const APP_SERVER_PROTOCOL_NAME: &[u8] =
    b"agents-orchestration/app-server/1";
const STREAMS_PER_CONNECTION: u32 = 100;

pub type ServiceEndpoint = Reception<PeerConnection>;

impl ServiceEndpoint {
    pub fn open(
        front_door: &FrontDoor,
        secret: &EndpointSecret,
        accepted_protocols: Vec<Vec<u8>>,
    ) -> Result<Self, PeerError> {
        let endpoint = SecureEndpoint::open(
            front_door,
            secret,
            accepted_protocols,
            STREAMS_PER_CONNECTION,
        )?;
        Ok(Self::welcome_at(endpoint, |caller| ready(Ok(caller))))
    }

    pub async fn connect(
        &self,
        peer: &PeerAddress,
        protocol: &[u8],
    ) -> Result<PeerConnection, PeerError> {
        link_in_time(self.endpoint.connect(peer, protocol)).await
    }
}
