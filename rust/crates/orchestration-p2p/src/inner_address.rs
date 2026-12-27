use std::net::{Ipv6Addr, SocketAddr};

use orchestration_core::peer_address::ENDPOINT_PUBLIC_KEY_LENGTH;
use sha2::{Digest, Sha256};

const INNER_ADDRESS_DOMAIN: &[u8] = b"agents-orchestration/inner-address/1";
const INNER_ADDRESS_LENGTH: usize = 16;
const PRIVATE_NETWORK_START: u8 = 0xfd;
const INNER_PORT: u16 = 1;

#[must_use]
pub fn inner_address_of(
    endpoint_public_key: &[u8; ENDPOINT_PUBLIC_KEY_LENGTH],
) -> SocketAddr {
    let mut digest = Sha256::new();
    digest.update(INNER_ADDRESS_DOMAIN);
    digest.update(endpoint_public_key);
    let fingerprint: [u8; 32] = digest.finalize().into();

    let mut octets = [0; INNER_ADDRESS_LENGTH];
    octets.copy_from_slice(&fingerprint[..INNER_ADDRESS_LENGTH]);
    octets[0] = PRIVATE_NETWORK_START;
    SocketAddr::from((Ipv6Addr::from(octets), INNER_PORT))
}
