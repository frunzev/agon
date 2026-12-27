use std::fmt;
use std::net::SocketAddr;

use ed25519_dalek::SigningKey;
use orchestration_core::peer_address::PeerAddress;
use sha2::{Digest, Sha256};
use x25519_dalek::{PublicKey, SharedSecret, StaticSecret};
use zeroize::Zeroizing;

use crate::endpoint_secret::EndpointSecret;
use crate::peer_error::PeerError;

pub const DOOR_KEY_LENGTH: usize = 32;
const DOOR_SECRET_DOMAIN: &[u8] = b"agents-orchestration/door-secret/1";
const DOOR_KEY_DOMAIN: &[u8] = b"agents-orchestration/door-key/1";

pub type DoorKey = Zeroizing<[u8; DOOR_KEY_LENGTH]>;

#[derive(Default)]
pub struct DoorKeys {
    pub sending: DoorKey,
    pub receiving: DoorKey,
}

impl fmt::Debug for DoorKeys {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.debug_struct("DoorKeys").finish_non_exhaustive()
    }
}

pub struct EndpointKeys {
    signing_key: SigningKey,
    door_secret: StaticSecret,
}

impl fmt::Debug for EndpointKeys {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("EndpointKeys")
            .finish_non_exhaustive()
    }
}

impl EndpointKeys {
    #[must_use]
    pub fn from_secret(secret: &EndpointSecret) -> Self {
        let mut door_seed = DoorKey::default();
        hash_into(&mut door_seed, &[DOOR_SECRET_DOMAIN, secret.as_slice()]);
        Self {
            signing_key: SigningKey::from_bytes(secret),
            door_secret: StaticSecret::from(*door_seed),
        }
    }

    #[must_use]
    pub fn address_at(
        &self,
        direct_addresses: Vec<SocketAddr>,
    ) -> PeerAddress {
        PeerAddress {
            endpoint_public_key: self.signing_key.verifying_key().to_bytes(),
            door_public_key: PublicKey::from(&self.door_secret).to_bytes(),
            direct_addresses,
        }
    }

    pub fn derive_door_keys(
        &self,
        peer: &PeerAddress,
    ) -> Result<Box<DoorKeys>, PeerError> {
        let peer_door_key = PublicKey::from(peer.door_public_key);
        let shared_secret = self.door_secret.diffie_hellman(&peer_door_key);
        if !shared_secret.was_contributory() {
            return Err(PeerError::InvalidPublicKey);
        }

        let own = self.address_at(Vec::new());
        let mut keys = Box::<DoorKeys>::default();
        derive_door_key(&mut keys.sending, &shared_secret, &own, peer);
        derive_door_key(&mut keys.receiving, &shared_secret, peer, &own);
        Ok(keys)
    }

    pub(crate) fn signing_key(&self) -> &SigningKey {
        &self.signing_key
    }
}

fn derive_door_key(
    door_key: &mut DoorKey,
    shared_secret: &SharedSecret,
    sender: &PeerAddress,
    receiver: &PeerAddress,
) {
    let recipe: [&[u8]; 6] = [
        DOOR_KEY_DOMAIN,
        shared_secret.as_bytes(),
        &sender.endpoint_public_key,
        &sender.door_public_key,
        &receiver.endpoint_public_key,
        &receiver.door_public_key,
    ];
    hash_into(door_key, &recipe);
}

fn hash_into(hash: &mut [u8; DOOR_KEY_LENGTH], parts: &[&[u8]]) {
    let mut digest = Sha256::new();
    for part in parts {
        digest.update(part);
    }
    digest.finalize_into(hash.into());
}
