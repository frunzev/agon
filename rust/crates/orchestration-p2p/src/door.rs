mod inner_socket;

use std::io;
use std::net::SocketAddr;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use orchestration_core::device::RunnerLink;
use orchestration_core::peer_address::{
    ENDPOINT_PUBLIC_KEY_LENGTH, NO_COURIER, PeerAddress,
};
use tokio::sync::{broadcast, mpsc};
use tokio::time::{interval, timeout};

use crate::courier::Courier;
use crate::doorkeeper::{Arrival, Doorkeeper, Letter, Route};
use crate::endpoint_keys::EndpointKeys;
use crate::front_door::FrontDoor;
use crate::inner_address::{
    courier_place_of, inner_address_of, is_courier_place,
};
use crate::open_connections::{OpenConnection, OpenConnections};
use crate::peer_error::PeerError;
use crate::sealed_datagram::read_clock;

const REACHED_PEER_BACKLOG: usize = 64;
const GREETING_INTERVAL: Duration = Duration::from_millis(500);
const REACHING_LIMIT: Duration = Duration::from_secs(5);
const GREETINGS_BEFORE_COURIER: usize = 2;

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
        if let Some(courier) = &self.courier {
            let mut others = self.known_addresses();
            others
                .retain(|peer| !self.way_out.opens(&peer.endpoint_public_key));
            courier.know_only(&others);
        }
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

    pub(crate) async fn reach(
        &self,
        peer: &PeerAddress,
        may_leave_network: bool,
    ) -> Result<(), PeerError> {
        self.way_out
            .socket()
            .wait_until_writable()
            .await
            .map_err(PeerError::Socket)?;
        let mut reached_peers = self.reached_peers.subscribe();
        let mut greeting_times = interval(GREETING_INTERVAL);
        let search = async {
            let mut greeting_count = 0;
            loop {
                tokio::select! {
                    _ = greeting_times.tick() => {
                        let near_place_count = self.greet_nearby(peer)?;
                        let is_silent_nearby = near_place_count == 0
                            || greeting_count >= GREETINGS_BEFORE_COURIER;
                        if may_leave_network && is_silent_nearby {
                            self.greet_by_courier(peer)?;
                        }
                        greeting_count += 1;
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
        let route = self.doorkeeper().route_to(endpoint_public_key);
        route.map_or(RunnerLink::Unreachable, |route| {
            if is_courier_place(route.remote) {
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
        // Otherwise packets would still try the left network for a while.
        doorkeeper.keep_ways_to(|place| {
            is_courier_place(place)
                || surroundings.shares_network_with(place.ip())
        });
    }

    fn greet_nearby(&self, peer: &PeerAddress) -> Result<usize, PeerError> {
        let now = read_clock()?;
        let peer_key = &peer.endpoint_public_key;
        let mut doorkeeper = self.doorkeeper();
        let surroundings = self.way_out.socket().surroundings();
        let mut places = peer.direct_addresses.clone();
        places.extend(doorkeeper.places_of(peer_key));
        let places = surroundings.choose_places(&places);
        drop(surroundings);

        for place in &places {
            let greeting = doorkeeper.greet(peer_key, *place, now)?;
            self.post(greeting.as_slice())?;
        }
        Ok(places.len())
    }

    fn greet_by_courier(&self, peer: &PeerAddress) -> Result<(), PeerError> {
        if self.courier.is_none() || peer.courier_public_key == NO_COURIER {
            return Ok(());
        }
        let place = courier_place_of(&peer.courier_public_key);
        let peer_key = &peer.endpoint_public_key;
        let greeting =
            self.doorkeeper().greet(peer_key, place, read_clock()?)?;
        self.post(greeting.as_slice())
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
