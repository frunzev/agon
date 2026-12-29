use std::collections::BTreeSet;
use std::net::SocketAddr;

use orchestration_core::peer_address::PeerAddress;
use orchestration_security::peer_address_check::check_peer_address;

use crate::doorkeeper::Doorkeeper;
use crate::doorkeeper::known_peer::KnownPeer;
use crate::inner_address::inner_address_of;
use crate::peer_error::PeerError;
use crate::sealed_datagram::SendTime;

impl Doorkeeper {
    pub fn remember(&mut self, peer: &PeerAddress) -> Result<(), PeerError> {
        let own = self.keys.address_at(Vec::new());
        if peer.endpoint_public_key == own.endpoint_public_key {
            return Err(PeerError::OwnAddress);
        }
        check_peer_address(peer)?;

        let inner_address = inner_address_of(&peer.endpoint_public_key);
        if let Some(known_peer) = self.peers.get_mut(&inner_address)
            && known_peer.address.door_public_key == peer.door_public_key
        {
            known_peer.address = peer.clone();
            return Ok(());
        }

        let door_keys = self.keys.derive_door_keys(peer)?;
        let removed_at = self.removed_at.get(&inner_address);
        let known_since = *removed_at.unwrap_or(&self.opened_at);
        let known_peer = KnownPeer::new(peer.clone(), door_keys, known_since);
        self.peers.insert(inner_address, known_peer);
        Ok(())
    }

    pub fn know_only(
        &mut self,
        peers: &[PeerAddress],
        now: SendTime,
    ) -> Result<(), PeerError> {
        let mut kept_addresses = BTreeSet::new();
        let mut first_problem = None;
        for peer in peers {
            let inner_address = inner_address_of(&peer.endpoint_public_key);
            let outcome = if kept_addresses.contains(&inner_address) {
                Err(PeerError::RepeatedPeer)
            } else {
                self.remember(peer)
            };
            match outcome {
                Ok(()) => {
                    kept_addresses.insert(inner_address);
                }
                Err(problem) => {
                    first_problem.get_or_insert(problem);
                }
            }
        }

        let removed_at = self.steady_clock.read(now).steady_time;
        let is_removed = |inner_address: &SocketAddr, _: &mut KnownPeer| {
            !kept_addresses.contains(inner_address)
        };
        for (inner_address, _) in self.peers.extract_if(.., is_removed) {
            self.removed_at.insert(inner_address, removed_at);
        }
        first_problem.map_or(Ok(()), Err)
    }

    #[must_use]
    pub fn known_addresses(&self) -> Vec<PeerAddress> {
        let known_peers = self.peers.values();
        known_peers.map(|peer| peer.address.clone()).collect()
    }
}
