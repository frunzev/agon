use ed25519_dalek::VerifyingKey;
use orchestration_core::peer_address::{DOOR_PUBLIC_KEY_LENGTH, PeerAddress};
use x25519_dalek::{PublicKey, StaticSecret};

use crate::error::SecurityError;

pub const DIRECT_ADDRESS_LIMIT: usize = 16;
const TRIAL_SECRET: [u8; DOOR_PUBLIC_KEY_LENGTH] = [1; DOOR_PUBLIC_KEY_LENGTH];

pub fn check_peer_address(
    peer_address: &PeerAddress,
) -> Result<(), SecurityError> {
    if peer_address.direct_addresses.len() > DIRECT_ADDRESS_LIMIT {
        return Err(SecurityError::TooManyAddresses);
    }

    let endpoint_key =
        VerifyingKey::from_bytes(&peer_address.endpoint_public_key)
            .map_err(|_| SecurityError::InvalidLinkKey)?;
    if endpoint_key.is_weak() {
        return Err(SecurityError::InvalidLinkKey);
    }

    let door_key = PublicKey::from(peer_address.door_public_key);
    let trial = StaticSecret::from(TRIAL_SECRET).diffie_hellman(&door_key);
    if !trial.was_contributory() {
        return Err(SecurityError::InvalidLinkKey);
    }
    Ok(())
}
