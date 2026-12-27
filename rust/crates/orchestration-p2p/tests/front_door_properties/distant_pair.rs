use std::io;
use std::net::{IpAddr, Ipv4Addr, UdpSocket};
use std::time::Duration;

use orchestration_p2p::endpoint_secret::EndpointSecret;
use orchestration_p2p::network::Network;
use orchestration_p2p::peer_connection::{PeerConnection, PeerStream};
use orchestration_p2p::peer_error::PeerError;
use orchestration_p2p::surroundings::{NetworkReach, Surroundings};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::time::timeout;

use crate::town::{Machine, pair};

const QUIET_TIME: Duration = Duration::from_millis(200);
const LONGEST_DATAGRAM: usize = 2048;
const MESSAGE: &[u8] = b"are you there";

pub struct DistantPair {
    pub home: Machine,
    _laptop: Machine,
    pub link: PeerConnection,
    pub guest: PeerConnection,
}

pub fn on_another_network(reach: NetworkReach) -> Surroundings {
    let other_network = Network {
        own_ip: IpAddr::from(Ipv4Addr::new(192, 168, 7, 20)),
        prefix_length: 24,
    };
    Surroundings {
        networks: vec![other_network],
        reach,
    }
}

pub fn has_mail(socket: &UdpSocket) -> io::Result<bool> {
    socket.set_nonblocking(true)?;
    Ok(socket.recv(&mut [0; LONGEST_DATAGRAM]).is_ok())
}

pub async fn link_from_elsewhere(
    laptop_secret: &EndpointSecret,
    home_secret: &EndpointSecret,
    ip: IpAddr,
) -> Result<DistantPair, PeerError> {
    let surroundings = on_another_network(NetworkReach::AnyNetwork);
    let laptop = Machine::open(laptop_secret, ip)?;
    let home = Machine::open_among(home_secret, ip, surroundings)?;
    pair(&laptop, &home)?;
    let (link, guest) =
        tokio::try_join!(laptop.dial(&home.address), home.endpoint.accept())?;
    Ok(DistantPair {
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

async fn is_told(from: &mut PeerStream, to: &mut PeerStream) -> bool {
    let talk = async {
        from.write_all(MESSAGE).await?;
        let mut heard = [0; MESSAGE.len()];
        to.read_exact(&mut heard).await?;
        Ok::<_, io::Error>(heard)
    };
    let heard = timeout(QUIET_TIME, talk).await;
    matches!(heard, Ok(Ok(heard)) if heard == MESSAGE)
}

pub async fn tell_both_ways(talk: &mut [PeerStream; 2]) -> [bool; 2] {
    let [from_link, from_guest] = talk;
    [
        is_told(from_link, from_guest).await,
        is_told(from_guest, from_link).await,
    ]
}
