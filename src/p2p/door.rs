mod inner_socket;
pub(crate) mod way_search;

use std::io;
use std::net::SocketAddr;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use agon_shared::encryption::ENDPOINT_PUBLIC_KEY_LENGTH;
use orchestration_core::device::RunnerLink;
use orchestration_core::peer_address::PeerAddress;
use tokio::sync::{broadcast, mpsc};

use crate::courier::Courier;
use crate::doorkeeper::{Arrival, Doorkeeper, Letter, Route};
use crate::endpoint_keys::EndpointKeys;
use crate::front_door::FrontDoor;
use crate::inner_address::{inner_address_of, is_courier_place};
use crate::open_connections::{OpenConnection, OpenConnections};
use crate::peer_error::PeerError;
use crate::sealed_datagram::read_clock;
use crate::surroundings::NetworkReach;

const REACHED_PEER_BACKLOG: usize = 64;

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
    courier: Option<Courier>,
    courier_turn: Mutex<()>,
    packets: Mutex<mpsc::Receiver<InnerPacket>>,
    reached_peers: broadcast::Sender<[u8; ENDPOINT_PUBLIC_KEY_LENGTH]>,
    connections: OpenConnections,
}

impl Door {
    pub(crate) fn new(
        keys: EndpointKeys,
        way_out: FrontDoor,
        courier: Option<Courier>,
        packets: mpsc::Receiver<InnerPacket>,
    ) -> Result<Self, PeerError> {
        let own_address = keys.address_at(Vec::new());
        let (reached_peers, _) = broadcast::channel(REACHED_PEER_BACKLOG);
        Ok(Self {
            endpoint_public_key: own_address.endpoint_public_key,
            doorkeeper: Mutex::new(Doorkeeper::new(keys, read_clock()?)),
            way_out,
            courier,
            courier_turn: Mutex::default(),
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
        self.instruct_courier();
        for connection in self.connections.list_held() {
            if !self.knows(&connection.remote_public_key) {
                connection.cut_off();
            }
        }
        outcome
    }

    pub(crate) fn instruct_courier(&self) {
        let Some(courier) = &self.courier else {
            return;
        };
        let _turn = self
            .courier_turn
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        if self.way_out.reach() == NetworkReach::AnyNetwork {
            let mut others = self.known_addresses();
            others
                .retain(|peer| !self.way_out.opens(&peer.endpoint_public_key));
            courier.serve_only(&others);
        } else {
            courier.pause();
            self.doorkeeper().forget_courier_ways();
        }
    }

    pub(crate) fn has_running_courier(&self) -> bool {
        self.courier.as_ref().is_some_and(Courier::is_running)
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

    pub(crate) fn is_linked_to(&self, peer: &PeerAddress) -> bool {
        let place = inner_address_of(&peer.endpoint_public_key);
        self.count_connections_from(place) > 0
    }

    pub(crate) async fn leave_front_door(&self) {
        self.way_out.remove_door(self);
        if let Some(courier) = &self.courier {
            courier.close().await;
        }
    }

    pub(crate) fn known_addresses(&self) -> Vec<PeerAddress> {
        self.doorkeeper().known_addresses()
    }

    pub(crate) fn receive(
        &self,
        datagram: &[u8],
        route: Route,
    ) -> Result<Option<InnerPacket>, PeerError> {
        let now = read_clock()?;
        let mut doorkeeper = self.doorkeeper();
        if is_courier_place(route.remote) && !self.has_running_courier() {
            return Ok(None);
        }
        let arrival = doorkeeper.receive(datagram, route, now)?;
        drop(doorkeeper);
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
            match self.send(letter) {
                Err(problem)
                    if problem.kind() != io::ErrorKind::WouldBlock =>
                {
                    return Err(PeerError::Socket(problem));
                }
                _ => {}
            }
        }
        Ok(())
    }

    fn send(&self, letter: &Letter) -> io::Result<()> {
        if !is_courier_place(letter.route.remote) {
            return self.way_out.socket().send(letter);
        }
        if let Some(courier) = &self.courier {
            courier.send(letter);
        }
        Ok(())
    }

    pub(crate) fn link_kind(
        &self,
        endpoint_public_key: &[u8; ENDPOINT_PUBLIC_KEY_LENGTH],
    ) -> RunnerLink {
        let doorkeeper = self.doorkeeper();
        let route = doorkeeper.route_to(endpoint_public_key);
        let uses_courier = read_clock().is_ok_and(|now| {
            doorkeeper.uses_courier_to(endpoint_public_key, now)
        });
        drop(doorkeeper);
        route.map_or(RunnerLink::Unreachable, |route| {
            if uses_courier || is_courier_place(route.remote) {
                return RunnerLink::OtherNetwork;
            }
            let surroundings = self.way_out.socket().surroundings();
            surroundings.describe_link_to(route.remote.ip())
        })
    }

    pub(crate) fn note_own_places(&self) {
        let own_port = self.way_out.place().port();
        let mut doorkeeper = self.doorkeeper();
        let surroundings = self.way_out.socket().surroundings();
        doorkeeper.stand_at(surroundings.all_own_places(own_port));
        doorkeeper.keep_ways_to(|place| {
            is_courier_place(place)
                || surroundings.shares_network_with(place.ip())
        });
    }

    fn known_address(
        &self,
        endpoint_public_key: &[u8; ENDPOINT_PUBLIC_KEY_LENGTH],
    ) -> Option<PeerAddress> {
        self.doorkeeper().known_address(endpoint_public_key)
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
