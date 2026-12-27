use std::future::ready;

use orchestration_core::peer_address::PeerAddress;

use crate::endpoint_secret::EndpointSecret;
use crate::front_door::FrontDoor;
use crate::peer_connection::PeerConnection;
use crate::peer_error::PeerError;
use crate::reception::Reception;
use crate::secure_endpoint::{SecureEndpoint, link_in_time};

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
