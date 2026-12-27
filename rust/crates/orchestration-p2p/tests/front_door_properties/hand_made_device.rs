use std::net::{IpAddr, SocketAddr};
use std::sync::Arc;
use std::time::Duration;

use orchestration_p2p::doorkeeper::{Arrival, Doorkeeper, Letter, Route};
use orchestration_p2p::endpoint_keys::EndpointKeys;
use orchestration_p2p::endpoint_secret::EndpointSecret;
use orchestration_p2p::peer_address::PeerAddress;
use orchestration_p2p::peer_error::PeerError;
use orchestration_p2p::sealed_datagram::read_clock;
use tokio::net::UdpSocket;
use tokio::time::timeout;

use crate::town::ANY_PORT;

const PATIENCE: Duration = Duration::from_secs(3);
const LONGEST_DATAGRAM: usize = 2048;

pub struct HandMadeDevice {
    pub doorkeeper: Doorkeeper,
    pub street: Arc<UdpSocket>,
    pub address: PeerAddress,
}

impl HandMadeDevice {
    pub async fn open(
        secret: &EndpointSecret,
        ip: IpAddr,
    ) -> Result<Self, PeerError> {
        let street = open_street(ip).await?;
        let place = street.local_addr().map_err(PeerError::Socket)?;
        let keys = EndpointKeys::from_secret(secret);
        let address = keys.address_at(vec![place]);
        Ok(Self {
            doorkeeper: Doorkeeper::new(keys, read_clock()?),
            street: Arc::new(street),
            address,
        })
    }

    pub fn hear(
        &mut self,
        datagram: &[u8],
        from: SocketAddr,
    ) -> Result<Arrival, PeerError> {
        let route = Route {
            remote: from,
            local: Some(self.address.direct_addresses[0]),
        };
        self.doorkeeper.receive(datagram, route, read_clock()?)
    }

    pub fn write_greeting(
        &mut self,
        listener: &PeerAddress,
        place: SocketAddr,
    ) -> Result<Letter, PeerError> {
        self.doorkeeper
            .greet(&listener.endpoint_public_key, place, read_clock()?)?
            .ok_or(PeerError::Unreachable)
    }

    pub fn write_proof(
        &mut self,
        question: &[u8],
        place: SocketAddr,
    ) -> Result<Letter, PeerError> {
        match self.hear(question, place)? {
            Arrival::Replies(mut letters) => Ok(letters.remove(0)),
            _ => Err(PeerError::Unreachable),
        }
    }
}

pub async fn open_street(ip: IpAddr) -> Result<UdpSocket, PeerError> {
    UdpSocket::bind((ip, ANY_PORT))
        .await
        .map_err(PeerError::Socket)
}

pub async fn receive_mail(
    street: &UdpSocket,
) -> Result<(Vec<u8>, SocketAddr), PeerError> {
    let mut datagram = vec![0; LONGEST_DATAGRAM];
    let (length, from) = timeout(PATIENCE, street.recv_from(&mut datagram))
        .await
        .map_err(|_| PeerError::Unreachable)?
        .map_err(PeerError::Socket)?;
    datagram.truncate(length);
    Ok((datagram, from))
}

pub async fn collect_reply(
    street: &UdpSocket,
    letter: &Letter,
    listener: SocketAddr,
) -> Result<Vec<u8>, PeerError> {
    street
        .send_to(&letter.datagram, listener)
        .await
        .map_err(PeerError::Socket)?;
    let (reply, _from) = receive_mail(street).await?;
    Ok(reply)
}
