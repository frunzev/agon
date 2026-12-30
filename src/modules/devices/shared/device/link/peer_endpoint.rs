use std::sync::Arc;

use super::endpoint_secret::EndpointSecret;
use super::front_door::FrontDoor;
use super::peer_connection::PeerConnection;
use super::peer_error::PeerError;
use super::peer_link::PeerLink;
use super::reception::Reception;
use super::secure_endpoint::{SecureEndpoint, link_in_time};
use crate::devices::shared::PeerAddress;

pub const APPLICATION_PROTOCOL_NAME: &[u8] =
    b"agents-orchestration/peer-link/1";
const STREAMS_PER_LINK: u32 = 1;

pub type PeerEndpoint = Reception<PeerLink>;

impl PeerEndpoint {
    pub fn open(
        front_door: &FrontDoor,
        secret: &EndpointSecret,
    ) -> Result<Self, PeerError> {
        let accepted_protocols = vec![APPLICATION_PROTOCOL_NAME.to_vec()];
        let endpoint = SecureEndpoint::open(
            front_door,
            secret,
            accepted_protocols,
            STREAMS_PER_LINK,
        )?;
        Ok(Self::welcome_at(endpoint, PeerLink::answer))
    }

    pub async fn connect(
        &self,
        peer: &PeerAddress,
    ) -> Result<PeerLink, PeerError> {
        link_in_time(async {
            let connection = self
                .endpoint
                .connect(peer, APPLICATION_PROTOCOL_NAME)
                .await?;
            PeerLink::open(connection).await
        })
        .await
    }

    pub async fn connect_to_service(
        &self,
        service: &PeerAddress,
        protocol: &[u8],
    ) -> Result<PeerConnection, PeerError> {
        link_in_time(self.endpoint.connect(service, protocol)).await
    }

    pub async fn serve_links(self: Arc<Self>, serve_link: impl Fn(PeerLink)) {
        while let Ok(link) = self.accept().await {
            serve_link(link);
        }
    }
}
