use std::slice::from_ref;

use orchestration_p2p::endpoint_secret::EndpointSecret;
use orchestration_p2p::peer_address::PeerAddress;
use orchestration_p2p::peer_connection::{PeerConnection, PeerStream};
use orchestration_p2p::peer_endpoint::{
    APPLICATION_PROTOCOL_NAME, PeerEndpoint,
};
use orchestration_p2p::peer_error::PeerError;
use orchestration_p2p::service_endpoint::ServiceEndpoint;
use tokio::io::AsyncWriteExt;

use crate::own_machine::open_peer;
use crate::peer_link_properties::link_pair::open_plain_caller;

pub const LINK_GREETING: &[u8] = b"link";

pub struct Visit {
    pub home: PeerEndpoint,
    home_address: PeerAddress,
    caller: ServiceEndpoint,
}

impl Visit {
    pub fn prepare(
        caller_secret: &EndpointSecret,
        home_secret: &EndpointSecret,
    ) -> Result<Self, PeerError> {
        let (home, home_address) = open_peer(home_secret)?;
        let (caller, caller_address) = open_plain_caller(caller_secret)?;
        caller.know_only(from_ref(&home_address))?;
        home.know_only(&[caller_address])?;
        Ok(Self {
            home,
            home_address,
            caller,
        })
    }

    pub async fn call_silently(&self) -> Result<PeerConnection, PeerError> {
        self.caller
            .connect(&self.home_address, APPLICATION_PROTOCOL_NAME)
            .await
    }

    pub async fn call_and_speak(
        &self,
        opening: &[u8],
    ) -> Result<(PeerConnection, PeerStream), PeerError> {
        let connection = self.call_silently().await?;
        let mut stream = connection.open_stream().await?;
        stream
            .write_all(LINK_GREETING)
            .await
            .map_err(PeerError::Stream)?;
        stream.write_all(opening).await.map_err(PeerError::Stream)?;
        Ok((connection, stream))
    }
}
