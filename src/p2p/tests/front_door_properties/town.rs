use std::io;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};
use std::slice::from_ref;
use std::sync::Arc;
use std::time::Duration;

use orchestration_p2p::endpoint_keys::EndpointKeys;
use orchestration_p2p::endpoint_secret::EndpointSecret;
use orchestration_p2p::front_door::FrontDoor;
use orchestration_p2p::peer_address::PeerAddress;
use orchestration_p2p::peer_connection::PeerConnection;
use orchestration_p2p::peer_error::PeerError;
use orchestration_p2p::service_endpoint::ServiceEndpoint;
use orchestration_p2p::surroundings::Surroundings;
use proptest::prelude::*;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::runtime::{Builder, Runtime};
use tokio::time::{pause, sleep};

use crate::own_machine::inside_own_machine;

const ANSWERING_TIME: Duration = Duration::from_millis(100);
pub const ANY_PORT: u16 = 0;
pub const TOWN_PROTOCOL: &[u8] = b"town/1";

pub struct Machine {
    pub front_door: FrontDoor,
    pub endpoint: Arc<ServiceEndpoint>,
    pub address: PeerAddress,
}

impl Machine {
    pub fn open(
        secret: &EndpointSecret,
        ip: IpAddr,
    ) -> Result<Self, PeerError> {
        Self::open_among(secret, ip, inside_own_machine())
    }

    pub fn open_among(
        secret: &EndpointSecret,
        ip: IpAddr,
        surroundings: Surroundings,
    ) -> Result<Self, PeerError> {
        let front_door = FrontDoor::open(ip, &[], surroundings)?;
        Self::open_behind(front_door, secret)
    }

    pub fn open_behind(
        front_door: FrontDoor,
        secret: &EndpointSecret,
    ) -> Result<Self, PeerError> {
        let protocols = vec![TOWN_PROTOCOL.to_vec()];
        let endpoint = ServiceEndpoint::open(&front_door, secret, protocols)?;
        let place = front_door.place();
        let place = SocketAddr::new(place.ip().to_canonical(), place.port());
        let address =
            EndpointKeys::from_secret(secret).address_at(vec![place]);
        Ok(Self {
            front_door,
            endpoint: Arc::new(endpoint),
            address,
        })
    }

    pub fn place(&self) -> SocketAddr {
        self.address.direct_addresses[0]
    }

    pub async fn dial(
        &self,
        other: &PeerAddress,
    ) -> Result<PeerConnection, PeerError> {
        self.endpoint.connect(other, TOWN_PROTOCOL).await
    }

    pub async fn dial_in_vain(
        &self,
        other: &PeerAddress,
    ) -> Result<PeerConnection, PeerError> {
        let endpoint = Arc::clone(&self.endpoint);
        let other = other.clone();
        let dialing = tokio::spawn(async move {
            endpoint.connect(&other, TOWN_PROTOCOL).await
        });
        sleep(ANSWERING_TIME).await;
        pause();
        dialing.await.map_err(|_| PeerError::EndpointClosed)?
    }

    pub fn start_echoing(&self) {
        tokio::spawn(echo_every_caller(Arc::clone(&self.endpoint)));
    }
}

pub fn pair(first: &Machine, second: &Machine) -> Result<(), PeerError> {
    first.endpoint.know_only(from_ref(&second.address))?;
    second.endpoint.know_only(from_ref(&first.address))
}

pub fn open_pair(
    laptop_secret: &EndpointSecret,
    home_secret: &EndpointSecret,
    ip: IpAddr,
) -> Result<(Machine, Machine), PeerError> {
    let laptop = Machine::open(laptop_secret, ip)?;
    let home = Machine::open(home_secret, ip)?;
    pair(&laptop, &home)?;
    Ok((laptop, home))
}

async fn echo_every_caller(endpoint: Arc<ServiceEndpoint>) {
    while let Ok(connection) = endpoint.accept().await {
        tokio::spawn(echo_every_stream(connection));
    }
}

async fn echo_every_stream(connection: PeerConnection) {
    while let Ok(mut stream) = connection.accept_stream().await {
        let mut heard = Vec::new();
        if stream.read_to_end(&mut heard).await.is_ok() {
            let _is_echoed = stream.write_all(&heard).await.is_ok()
                && stream.shutdown().await.is_ok();
        }
    }
}

pub async fn hear_echo(
    connection: &PeerConnection,
    message: &[u8],
) -> Result<Vec<u8>, PeerError> {
    let mut stream = connection.open_stream().await?;
    stream.write_all(message).await.map_err(PeerError::Stream)?;
    stream.shutdown().await.map_err(PeerError::Stream)?;
    let mut echo = Vec::new();
    stream
        .read_to_end(&mut echo)
        .await
        .map_err(PeerError::Stream)?;
    Ok(echo)
}

pub fn build_runtime() -> io::Result<Runtime> {
    Builder::new_current_thread().enable_all().build()
}

pub fn any_own_ip() -> impl Strategy<Value = IpAddr> {
    prop_oneof![
        Just(IpAddr::from(Ipv4Addr::LOCALHOST)),
        Just(IpAddr::from(Ipv6Addr::LOCALHOST)),
        Just(IpAddr::from(Ipv4Addr::LOCALHOST.to_ipv6_mapped())),
    ]
}
