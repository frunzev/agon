use std::io;
use std::net::{IpAddr, Ipv4Addr, UdpSocket};
use std::time::Duration;

use orchestration_p2p::endpoint_secret::EndpointSecret;
use orchestration_p2p::network::Network;
use orchestration_p2p::peer_connection::{PeerConnection, PeerStream};
use orchestration_p2p::peer_error::PeerError;
use orchestration_p2p::surroundings::Surroundings;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::time::timeout;

use crate::town::{Machine, open_pair};

const QUIET_TIME: Duration = Duration::from_millis(200);
const LONGEST_DATAGRAM: usize = 2048;
const MESSAGE: &[u8] = b"are you there";

pub struct LinkedPair {
    pub home: Machine,
    _laptop: Machine,
    pub link: PeerConnection,
    pub guest: PeerConnection,
}

pub fn on_another_network() -> Surroundings {
    let other_network = Network {
        own_ip: IpAddr::from(Ipv4Addr::new(192, 168, 7, 20)),
        prefix_length: 24,
    };
    Surroundings {
        networks: vec![other_network],
    }
}

pub fn has_mail(socket: &UdpSocket) -> io::Result<bool> {
    socket.set_nonblocking(true)?;
    Ok(socket.recv(&mut [0; LONGEST_DATAGRAM]).is_ok())
}

pub async fn link_two(
    laptop_secret: &EndpointSecret,
    home_secret: &EndpointSecret,
    ip: IpAddr,
) -> Result<LinkedPair, PeerError> {
    let (laptop, home) = open_pair(laptop_secret, home_secret, ip)?;
    let (link, guest) =
        tokio::try_join!(laptop.dial(&home.address), home.endpoint.accept())?;
    Ok(LinkedPair {
        home,
        _laptop: laptop,
        link,
        guest,
    })
}

pub async fn start_talking(
    link: &PeerConnection,
    guest: &PeerConnection,
) -> Result<[PeerStream; 2], PeerError> {
    let mut from_link = link.open_stream().await?;
    from_link
        .write_all(MESSAGE)
        .await
        .map_err(PeerError::Stream)?;
    let mut from_guest = guest.accept_stream().await?;
    let mut heard = [0; MESSAGE.len()];
    from_guest
        .read_exact(&mut heard)
        .await
        .map_err(PeerError::Stream)?;
    Ok([from_link, from_guest])
}

async fn is_told(
    from: &mut PeerStream,
    to: &mut PeerStream,
    patience: Duration,
) -> bool {
    let talk = async {
        from.write_all(MESSAGE).await?;
        let mut heard = [0; MESSAGE.len()];
        to.read_exact(&mut heard).await?;
        Ok::<_, io::Error>(heard)
    };
    let heard = timeout(patience, talk).await;
    matches!(heard, Ok(Ok(heard)) if heard == MESSAGE)
}

pub async fn tell_both_ways(talk: &mut [PeerStream; 2]) -> [bool; 2] {
    tell_both_ways_within(QUIET_TIME, talk).await
}

pub async fn tell_both_ways_within(
    patience: Duration,
    [from_link, from_guest]: &mut [PeerStream; 2],
) -> [bool; 2] {
    [
        is_told(from_link, from_guest, patience).await,
        is_told(from_guest, from_link, patience).await,
    ]
}
