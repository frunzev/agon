use std::collections::BTreeSet;
use std::net::SocketAddr;

use mdns_sd::{Receiver, ResolvedService, ServiceDaemon, ServiceEvent};
use orchestration_core::peer_address::{
    DOOR_PUBLIC_KEY_LENGTH, ENDPOINT_PUBLIC_KEY_LENGTH, PeerAddress,
};
use orchestration_p2p::front_door::FrontDoor;
use orchestration_security::peer_address_check::DIRECT_ADDRESS_LIMIT;

use super::{
    APP_SERVER_SERVICE_TYPE, SERVER_ADDRESS_PROPERTY, start_service_daemon,
};
use crate::node_error::NodeError;
use crate::server_address::ServerAddress;

type ServerKeys = (
    [u8; ENDPOINT_PUBLIC_KEY_LENGTH],
    [u8; DOOR_PUBLIC_KEY_LENGTH],
);

pub(crate) struct LocalNetworkSearch {
    front_door: FrontDoor,
    daemon: ServiceDaemon,
    events: Receiver<ServiceEvent>,
    offered_servers: BTreeSet<ServerKeys>,
}

impl LocalNetworkSearch {
    pub(crate) fn start(front_door: &FrontDoor) -> Result<Self, NodeError> {
        let daemon = start_service_daemon(front_door)?;
        let events = daemon.browse(APP_SERVER_SERVICE_TYPE)?;
        Ok(Self {
            front_door: front_door.clone(),
            daemon,
            events,
            offered_servers: BTreeSet::new(),
        })
    }

    pub(crate) async fn next_server_address(&mut self) -> Option<PeerAddress> {
        loop {
            let announced_peer = self.next_announced_peer().await?;
            let server_keys = (
                announced_peer.endpoint_public_key,
                announced_peer.door_public_key,
            );
            if self.offered_servers.insert(server_keys) {
                return Some(announced_peer);
            }
        }
    }

    pub(crate) async fn find_moved_peer(
        &mut self,
        known_peer: &PeerAddress,
    ) -> Option<PeerAddress> {
        loop {
            let announced_peer = self.next_announced_peer().await?;
            if has_same_keys(&announced_peer, known_peer)
                && names_a_new_place(&announced_peer, known_peer)
            {
                return Some(put_places_first(&announced_peer, known_peer));
            }
        }
    }

    async fn next_announced_peer(&mut self) -> Option<PeerAddress> {
        loop {
            let event = self.events.recv_async().await.ok()?;
            if let ServiceEvent::ServiceResolved(service) = event
                && let Some(announced_peer) = read_announced_address(&service)
                && let Some(near_peer) = self.keep_near_places(announced_peer)
            {
                return Some(near_peer);
            }
        }
    }

    fn keep_near_places(&self, announced: PeerAddress) -> Option<PeerAddress> {
        let mut direct_addresses = Vec::new();
        for place in announced.direct_addresses {
            if self.front_door.shares_network_with(place.ip()) {
                direct_addresses.push(place);
            }
        }
        if direct_addresses.is_empty() {
            return None;
        }
        Some(PeerAddress {
            direct_addresses,
            ..announced
        })
    }
}

impl Drop for LocalNetworkSearch {
    fn drop(&mut self) {
        let _stopping = self.daemon.shutdown();
    }
}

#[must_use]
pub fn read_announced_address(
    service: &ResolvedService,
) -> Option<PeerAddress> {
    let announced_text =
        service.get_property_val_str(SERVER_ADDRESS_PROPERTY)?;
    let announced_address = ServerAddress::parse(announced_text).ok()?;
    let mut direct_addresses = Vec::new();
    for local_address in service.get_addresses() {
        let ip = local_address.to_ip_addr();
        direct_addresses.push(SocketAddr::new(ip, service.get_port()));
    }
    direct_addresses.sort_unstable();
    // An announcement speaks for its own network, never for a way beyond it.
    let near_address = announced_address.without_places();
    match near_address.with_direct_addresses(&direct_addresses) {
        ServerAddress::Peer(announced_peer) => Some(announced_peer),
        ServerAddress::Web(_) => None,
    }
}

fn has_same_keys(announced: &PeerAddress, known: &PeerAddress) -> bool {
    announced.endpoint_public_key == known.endpoint_public_key
        && announced.door_public_key == known.door_public_key
}

fn names_a_new_place(announced: &PeerAddress, known: &PeerAddress) -> bool {
    let mut announced_places = announced.direct_addresses.iter();
    announced_places.any(|place| !known.direct_addresses.contains(place))
}

fn put_places_first(
    announced: &PeerAddress,
    known: &PeerAddress,
) -> PeerAddress {
    let mut direct_addresses = announced.direct_addresses.clone();
    direct_addresses.extend_from_slice(&known.direct_addresses);
    direct_addresses.truncate(DIRECT_ADDRESS_LIMIT);
    PeerAddress {
        direct_addresses,
        ..known.clone()
    }
}
