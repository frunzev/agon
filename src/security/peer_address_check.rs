use agon_shared::encryption::SecurityError;
use ed25519_dalek::{PUBLIC_KEY_LENGTH, VerifyingKey};
use orchestration_core::peer_address::{
    DOOR_PUBLIC_KEY_LENGTH, NO_COURIER, PeerAddress,
};
use x25519_dalek::{PublicKey, StaticSecret};

pub const DIRECT_ADDRESS_LIMIT: usize = 16;
const TRIAL_SECRET: [u8; DOOR_PUBLIC_KEY_LENGTH] = [1; DOOR_PUBLIC_KEY_LENGTH];

pub fn check_peer_address(
    peer_address: &PeerAddress,
) -> Result<(), SecurityError> {
    if peer_address.direct_addresses.len() > DIRECT_ADDRESS_LIMIT {
        return Err(SecurityError::TooManyAddresses);
    }

    refuse_weak_key(&peer_address.endpoint_public_key)?;
    if peer_address.courier_public_key != NO_COURIER {
        refuse_weak_key(&peer_address.courier_public_key)?;
    }

    let door_key = PublicKey::from(peer_address.door_public_key);
    let trial = StaticSecret::from(TRIAL_SECRET).diffie_hellman(&door_key);
    if !trial.was_contributory() {
        return Err(SecurityError::InvalidLinkKey);
    }
    Ok(())
}

fn refuse_weak_key(
    public_key: &[u8; PUBLIC_KEY_LENGTH],
) -> Result<(), SecurityError> {
    let is_strong = VerifyingKey::from_bytes(public_key)
        .is_ok_and(|public_key| !public_key.is_weak());
    if is_strong {
        Ok(())
    } else {
        Err(SecurityError::InvalidLinkKey)
    }
}
