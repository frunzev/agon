use std::io::{self, IoSliceMut};
use std::net::SocketAddr;
use std::pin::Pin;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::task::{Context, Poll, ready};
use std::time::Duration;

use orchestration_core::device::RunnerLink;
use orchestration_core::peer_address::{
    ENDPOINT_PUBLIC_KEY_LENGTH, PeerAddress,
};
use quinn::udp::{RecvMeta, Transmit};
use quinn::{AsyncUdpSocket, UdpPoller};
use tokio::sync::{broadcast, mpsc};
use tokio::time::{interval, timeout};

use crate::doorkeeper::{Arrival, Doorkeeper, Letter, Route};
use crate::endpoint_keys::EndpointKeys;
use crate::front_door::FrontDoor;
use crate::inner_address::inner_address_of;
use crate::open_connections::{OpenConnection, OpenConnections};
use crate::peer_error::PeerError;
use crate::sealed_datagram::read_clock;

const REACHED_PEER_BACKLOG: usize = 64;
const GREETING_INTERVAL: Duration = Duration::from_millis(500);
const REACHING_LIMIT: Duration = Duration::from_secs(5);

#[derive(Debug)]
pub(crate) struct InnerPacket {
    from: SocketAddr,
    contents: Vec<u8>,
}

#[derive(Debug)]
pub(crate) struct Door {
    pub(crate) endpoint_public_key: [u8; ENDPOINT_PUBLIC_KEY_LENGTH],
    doorkeeper: Mutex<Doorkeeper>,
    way_out: FrontDoor,
    packets: Mutex<mpsc::Receiver<InnerPacket>>,
    reached_peers: broadcast::Sender<[u8; ENDPOINT_PUBLIC_KEY_LENGTH]>,
    connections: OpenConnections,
}

impl Door {
    pub(crate) fn new(
        keys: EndpointKeys,
        way_out: FrontDoor,
        packets: mpsc::Receiver<InnerPacket>,
    ) -> Result<Self, PeerError> {
        let own_address = keys.address_at(Vec::new());
        let (reached_peers, _) = broadcast::channel(REACHED_PEER_BACKLOG);
        Ok(Self {
            endpoint_public_key: own_address.endpoint_public_key,
            doorkeeper: Mutex::new(Doorkeeper::new(keys, read_clock()?)),
            way_out,
            packets: Mutex::new(packets),
            reached_peers,
            connections: OpenConnections::default(),
        })
    }

    pub(crate) fn know_only(
        &self,
        peers: &[PeerAddress],
    ) -> Result<(), PeerError> {
        let outcome = read_clock()
            .and_then(|now| self.doorkeeper().know_only(peers, now));
        for connection in self.connections.list_held() {
            if !self.knows(&connection.remote_public_key) {
                connection.cut_off();
            }
        }
        outcome
    }

    pub(crate) fn cut_off_everyone(&self) {
        for connection in self.connections.list_held() {
            connection.cut_off();
        }
    }

    pub(crate) fn admit(
        &self,
        connection: &Arc<OpenConnection>,
    ) -> Result<(), PeerError> {
        self.connections.add(connection);
        if self.knows(&connection.remote_public_key) {
            return Ok(());
        }
        connection.cut_off();
        Err(PeerError::UnknownPeer)
    }

    pub(crate) fn count_connections_from(&self, caller: SocketAddr) -> usize {
        let held_connections = self.connections.list_held();
        held_connections
            .iter()
            .filter(|held| !held.is_closed())
            .filter(|held| inner_address_of(&held.remote_public_key) == caller)
            .count()
    }

    pub(crate) fn leave_front_door(&self) {
        self.way_out.remove_door(self);
    }

    pub(crate) fn known_addresses(&self) -> Vec<PeerAddress> {
        self.doorkeeper().known_addresses()
    }

    pub(crate) async fn reach(
        &self,
        peer: &PeerAddress,
    ) -> Result<(), PeerError> {
        self.way_out
            .socket()
            .wait_until_writable()
            .await
            .map_err(PeerError::Socket)?;
        let mut reached_peers = self.reached_peers.subscribe();
        let mut greeting_times = interval(GREETING_INTERVAL);
        let mut round = 0;
        let search = async {
            loop {
                tokio::select! {
                    _ = greeting_times.tick() => {
                        self.greet(peer, round)?;
                        round += 1;
                    }
                    reached_key = reached_peers.recv() => {
                        if reached_key == Ok(peer.endpoint_public_key) {
                            return Ok(());
                        }
                    }
                }
            }
        };
        timeout(REACHING_LIMIT, search)
            .await
            .unwrap_or(Err(PeerError::Unreachable))
    }

    pub(crate) fn receive(
        &self,
        datagram: &[u8],
        route: Route,
    ) -> Result<Option<InnerPacket>, PeerError> {
        let now = read_clock()?;
        let arrival = self.doorkeeper().receive(datagram, route, now)?;
        match arrival {
            Arrival::Ignored => Ok(None),
            Arrival::Packet {
                from,
                contents,
                question,
            } => {
                self.post(question.as_slice())?;
                Ok(Some(InnerPacket { from, contents }))
            }
            Arrival::Replies(letters) => {
                self.post(&letters)?;
                Ok(None)
            }
            Arrival::Reached {
                endpoint_public_key,
                answer,
            } => {
                self.post(answer.as_slice())?;
                let _waiting_count =
                    self.reached_peers.send(endpoint_public_key);
                Ok(None)
            }
        }
    }

    fn post(&self, letters: &[Letter]) -> Result<(), PeerError> {
        for letter in letters {
            self.way_out
                .socket()
                .send_or_lose(letter)
                .map_err(PeerError::Socket)?;
        }
        Ok(())
    }

    pub(crate) fn link_kind(
        &self,
        endpoint_public_key: &[u8; ENDPOINT_PUBLIC_KEY_LENGTH],
    ) -> RunnerLink {
        let route = self.doorkeeper().route_to(endpoint_public_key);
        route.map_or(RunnerLink::Unreachable, |route| {
            let surroundings = self.way_out.socket().surroundings();
            surroundings.describe_link_to(route.remote.ip())
        })
    }

    pub(crate) fn note_own_places(&self) {
        let own_port = self.way_out.place().port();
        let mut doorkeeper = self.doorkeeper();
        let surroundings = self.way_out.socket().surroundings();
        doorkeeper.stand_at(surroundings.all_own_places(own_port));
    }

    fn greet(&self, peer: &PeerAddress, round: u32) -> Result<(), PeerError> {
        let now = read_clock()?;
        let peer_key = &peer.endpoint_public_key;
        let mut doorkeeper = self.doorkeeper();
        let surroundings = self.way_out.socket().surroundings();
        let mut places = peer.direct_addresses.clone();
        places.extend(doorkeeper.places_of(peer_key));
        let places = surroundings.choose_places(&places, round);
        drop(surroundings);

        for place in places {
            let greeting = doorkeeper.greet(peer_key, place, now)?;
            self.post(greeting.as_slice())?;
        }
        Ok(())
    }

    pub(crate) fn knows(
        &self,
        endpoint_public_key: &[u8; ENDPOINT_PUBLIC_KEY_LENGTH],
    ) -> bool {
        self.doorkeeper().knows(endpoint_public_key)
    }

    fn doorkeeper(&self) -> MutexGuard<'_, Doorkeeper> {
        self.doorkeeper
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }
}

impl AsyncUdpSocket for Door {
    fn create_io_poller(self: Arc<Self>) -> Pin<Box<dyn UdpPoller>> {
        self.way_out.socket().create_poller()
    }

    fn try_send(&self, transmit: &Transmit<'_>) -> io::Result<()> {
        let now = read_clock().map_err(io::Error::other)?;
        let letters = self
            .doorkeeper()
            .send_packet(transmit.destination, transmit.contents, now)
            .map_err(io::Error::other)?;
        for letter in &letters {
            self.way_out.socket().send(letter)?;
        }
        Ok(())
    }

    fn poll_recv(
        &self,
        context: &mut Context<'_>,
        buffers: &mut [IoSliceMut<'_>],
        metas: &mut [RecvMeta],
    ) -> Poll<io::Result<usize>> {
        let mut received = Vec::with_capacity(buffers.len());
        let mut packets =
            self.packets.lock().unwrap_or_else(PoisonError::into_inner);
        let received_count = ready!(packets.poll_recv_many(
            context,
            &mut received,
            buffers.len()
        ));
        if received_count == 0 {
            return Poll::Ready(Err(io::ErrorKind::NotConnected.into()));
        }

        for ((packet, buffer), meta) in received.iter().zip(buffers).zip(metas)
        {
            *meta = hand_over(packet, buffer);
        }
        Poll::Ready(Ok(received_count))
    }

    fn local_addr(&self) -> io::Result<SocketAddr> {
        Ok(inner_address_of(&self.endpoint_public_key))
    }

    fn may_fragment(&self) -> bool {
        self.way_out.socket().may_fragment()
    }
}

fn hand_over(packet: &InnerPacket, buffer: &mut [u8]) -> RecvMeta {
    let length = packet.contents.len().min(buffer.len());
    buffer[..length].copy_from_slice(&packet.contents[..length]);
    RecvMeta {
        addr: packet.from,
        len: length,
        stride: length,
        ecn: None,
        dst_ip: None,
    }
}
