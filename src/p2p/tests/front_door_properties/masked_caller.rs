use std::io;
use std::net::{Ipv4Addr, SocketAddr};
use std::sync::Arc;

use orchestration_p2p::doorkeeper::{Arrival, Doorkeeper, Letter, Route};
use orchestration_p2p::endpoint_keys::EndpointKeys;
use orchestration_p2p::endpoint_secret::EndpointSecret;
use orchestration_p2p::inner_address::inner_address_of;
use orchestration_p2p::link_encryption::{
    configure_dialing, configure_endpoint,
};
use orchestration_p2p::peer_address::PeerAddress;
use orchestration_p2p::peer_error::PeerError;
use orchestration_p2p::sealed_datagram::read_clock;
use quinn::{Connecting, Endpoint, TokioRuntime};
use tokio::net::UdpSocket;

use crate::town::TOWN_PROTOCOL;

const LONGEST_DATAGRAM: usize = 2048;
const ANY_OWN_PLACE: (Ipv4Addr, u16) = (Ipv4Addr::LOCALHOST, 0);

struct CallerDoor {
    doorkeeper: Doorkeeper,
    street: UdpSocket,
    home: PeerAddress,
}

impl CallerDoor {
    async fn open(
        secret: &EndpointSecret,
        home: &PeerAddress,
    ) -> Result<Self, PeerError> {
        let mut doorkeeper =
            Doorkeeper::new(EndpointKeys::from_secret(secret), read_clock()?);
        doorkeeper.remember(home)?;
        let street = bind_own_socket().await?;
        let own_place = street.local_addr().map_err(PeerError::Socket)?;
        doorkeeper.stand_at(vec![own_place]);
        let mut door = Self {
            doorkeeper,
            street,
            home: home.clone(),
        };
        door.meet_home().await?;
        Ok(door)
    }

    async fn meet_home(&mut self) -> Result<(), PeerError> {
        let home_key = self.home.endpoint_public_key;
        let home_place = self.home.direct_addresses[0];
        let greeting =
            self.doorkeeper
                .greet(&home_key, home_place, read_clock()?)?;
        self.post(greeting).await?;

        let mut datagram = [0; LONGEST_DATAGRAM];
        let mut is_home_asking = true;
        while is_home_asking || self.doorkeeper.places_of(&home_key).is_empty()
        {
            let (length, from) =
                receive_from(&self.street, &mut datagram).await?;
            let arrival = self.hear(&datagram[..length], from)?;
            if let Arrival::Replies(letters) = arrival {
                self.post(letters).await?;
                is_home_asking = false;
            }
        }
        Ok(())
    }

    fn hear(
        &mut self,
        datagram: &[u8],
        from: SocketAddr,
    ) -> Result<Arrival, PeerError> {
        let route = Route {
            remote: from,
            local: None,
        };
        self.doorkeeper.receive(datagram, route, read_clock()?)
    }

    async fn post(
        &self,
        letters: impl IntoIterator<Item = Letter>,
    ) -> Result<(), PeerError> {
        for letter in letters {
            self.street
                .send_to(&letter.datagram, letter.route.remote)
                .await
                .map_err(PeerError::Socket)?;
        }
        Ok(())
    }

    async fn carry(mut self, tunnel: UdpSocket) -> Result<(), PeerError> {
        let to_home = inner_address_of(&self.home.endpoint_public_key);
        let mut outward = [0; LONGEST_DATAGRAM];
        let mut homeward = [0; LONGEST_DATAGRAM];
        let mut inside = SocketAddr::from(ANY_OWN_PLACE);

        loop {
            tokio::select! {
                arrival = receive_from(&tunnel, &mut outward) => {
                    let (length, from) = arrival?;
                    inside = from;
                    let letters = self.doorkeeper.send_packet(
                        to_home,
                        &outward[..length],
                        read_clock()?,
                    )?;
                    self.post(letters).await?;
                }
                arrival = receive_from(&self.street, &mut homeward) => {
                    let (length, from) = arrival?;
                    let arrival = self.hear(&homeward[..length], from)?;
                    if let Arrival::Packet { contents, .. } = arrival {
                        tunnel
                            .send_to(&contents, inside)
                            .await
                            .map_err(PeerError::Socket)?;
                    }
                }
            }
        }
    }
}

pub async fn call_with_mask(
    caller_secret: &EndpointSecret,
    mask_secret: &EndpointSecret,
    home: &PeerAddress,
) -> Result<Connecting, PeerError> {
    let door = CallerDoor::open(caller_secret, home).await?;
    let tunnel = bind_own_socket().await?;
    let tunnel_place = tunnel.local_addr().map_err(PeerError::Socket)?;
    tokio::spawn(door.carry(tunnel));

    let dialing = configure_dialing(
        &EndpointKeys::from_secret(mask_secret),
        home.endpoint_public_key,
        TOWN_PROTOCOL,
    )?;
    let endpoint = open_plain_endpoint().map_err(PeerError::Socket)?;
    Ok(endpoint.connect_with(dialing, tunnel_place, "mask")?)
}

fn open_plain_endpoint() -> io::Result<Endpoint> {
    let socket = std::net::UdpSocket::bind(ANY_OWN_PLACE)?;
    let runtime = Arc::new(TokioRuntime);
    Endpoint::new(configure_endpoint(), None, socket, runtime)
}

async fn bind_own_socket() -> Result<UdpSocket, PeerError> {
    UdpSocket::bind(ANY_OWN_PLACE)
        .await
        .map_err(PeerError::Socket)
}

async fn receive_from(
    socket: &UdpSocket,
    buffer: &mut [u8],
) -> Result<(usize, SocketAddr), PeerError> {
    socket.recv_from(buffer).await.map_err(PeerError::Socket)
}
