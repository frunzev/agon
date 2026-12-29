use std::net::IpAddr;
use std::slice::from_ref;
use std::time::Duration;

use orchestration_p2p::endpoint_secret::EndpointSecret;
use orchestration_p2p::peer_connection::{PeerConnection, PeerStream};
use orchestration_p2p::peer_error::PeerError;
use tokio::io::AsyncWriteExt;
use tokio::time::{sleep, timeout};

use crate::town::{Machine, open_pair};

const PATIENCE: Duration = Duration::from_secs(3);
pub const DELIVERY_TIME: Duration = Duration::from_millis(100);

pub struct Visit {
    pub laptop: Machine,
    pub home: Machine,
    pub link: PeerConnection,
}

pub struct Delivery {
    pub arrived: PeerStream,
    _sent: PeerStream,
    _guest: PeerConnection,
}

impl Visit {
    pub async fn begin(
        secrets: &[EndpointSecret; 2],
        ip: IpAddr,
    ) -> Result<Self, PeerError> {
        let (laptop, home) = open_pair(&secrets[0], &secrets[1], ip)?;
        let link = laptop.dial(&home.address).await?;
        Ok(Self { laptop, home, link })
    }

    pub async fn take_guest(&self) -> Result<PeerConnection, PeerError> {
        timeout(PATIENCE, self.home.endpoint.accept())
            .await
            .map_err(|_| PeerError::Unreachable)?
    }

    pub async fn ask(&self, words: &[u8]) -> Result<PeerStream, PeerError> {
        let mut stream = self.link.open_stream().await?;
        stream.write_all(words).await.map_err(PeerError::Stream)?;
        stream.shutdown().await.map_err(PeerError::Stream)?;
        sleep(DELIVERY_TIME).await;
        Ok(stream)
    }

    pub async fn deliver(&self, words: &[u8]) -> Result<Delivery, PeerError> {
        let guest = self.take_guest().await?;
        let sent = self.ask(words).await?;
        let arrived = guest.accept_stream().await?;
        Ok(Delivery {
            arrived,
            _sent: sent,
            _guest: guest,
        })
    }

    pub fn remove_laptop(&self) -> Result<(), PeerError> {
        self.home.endpoint.know_only(&[])
    }

    pub fn take_laptop_back(&self) -> Result<(), PeerError> {
        self.home.endpoint.know_only(from_ref(&self.laptop.address))
    }
}
