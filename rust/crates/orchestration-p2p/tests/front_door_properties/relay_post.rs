use std::collections::BTreeSet;
use std::future::ready;
use std::io;
use std::net::{Ipv4Addr, TcpListener};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use iroh_relay::RelayConfig;
use iroh_relay::server::{
    self, Access, AccessControl, ClientRequest, RelayUrls, Server,
    ServerConfig,
};
use orchestration_p2p::courier::{RelayMap, RelayUrl};
use orchestration_p2p::endpoint_secret::EndpointSecret;
use orchestration_p2p::front_door::FrontDoor;
use orchestration_p2p::peer_address::PeerAddress;
use orchestration_p2p::peer_error::PeerError;
use orchestration_p2p::surroundings::Surroundings;

use crate::own_machine::OWN_IP;
use crate::town::{ANY_PORT, Machine};

#[derive(Clone, Debug, Default)]
struct GuestList {
    couriers: Arc<Mutex<BTreeSet<[u8; 32]>>>,
}

impl GuestList {
    fn lock(&self) -> MutexGuard<'_, BTreeSet<[u8; 32]>> {
        self.couriers.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl AccessControl for GuestList {
    fn on_connect(
        &self,
        request: &ClientRequest,
    ) -> impl Future<Output = Access> + Send {
        self.lock().insert(*request.endpoint_id().as_bytes());
        ready(Access::Allow)
    }
}

pub struct RelayPost {
    pub relays: RelayMap,
    guests: GuestList,
    _server: Server,
}

impl RelayPost {
    pub async fn open() -> Result<Self, PeerError> {
        Self::start().await.map_err(PeerError::Socket)
    }

    async fn start() -> io::Result<Self> {
        let waiting = TcpListener::bind((Ipv4Addr::LOCALHOST, ANY_PORT))?;
        let url = format!("http://{}", waiting.local_addr()?);
        let url: RelayUrl = url.parse().map_err(io::Error::other)?;
        let own_urls = RelayUrls::new([url.clone()]);

        let mut relay = server::RelayConfig::from_http_listener(waiting)?;
        let guests = GuestList::default();
        relay.access = Arc::new(guests.clone());
        relay.relay_urls = Some(own_urls.map_err(io::Error::other)?);
        let mut config = ServerConfig::default();
        config.relay = Some(relay);
        let server = Server::spawn(config).await.map_err(io::Error::other)?;
        Ok(Self {
            relays: RelayMap::from(RelayConfig::new(url, None)),
            guests,
            _server: server,
        })
    }

    pub fn was_visited_by(&self, machine: &PeerAddress) -> bool {
        self.guests.lock().contains(&machine.courier_public_key)
    }

    pub fn open_machine(
        &self,
        secret: &EndpointSecret,
        surroundings: Surroundings,
    ) -> Result<Machine, PeerError> {
        let front_door = FrontDoor::open(OWN_IP, &[], surroundings)?;
        front_door.send_couriers_through(self.relays.clone());
        Machine::open_behind(front_door, secret)
    }
}
