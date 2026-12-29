use std::net::{IpAddr, Ipv6Addr, SocketAddr};

use orchestration_core::peer_address::{
    COURIER_PUBLIC_KEY_LENGTH, ENDPOINT_PUBLIC_KEY_LENGTH,
};
use sha2::{Digest, Sha256};

const INNER_ADDRESS_DOMAIN: &[u8] = b"agents-orchestration/inner-address/1";
const COURIER_PLACE_DOMAIN: &[u8] = b"agents-orchestration/courier-place/1";
const PRIVATE_NETWORK_START: [u8; 1] = [0xfd];
// RFC 9637 keeps 3fff::/20 for documentation, so no real place is in it.
const COURIER_NETWORK_START: [u8; 3] = [0x3f, 0xff, 0x00];
const INNER_ADDRESS_LENGTH: usize = 16;
const INNER_PORT: u16 = 1;

#[must_use]
pub fn inner_address_of(
    endpoint_public_key: &[u8; ENDPOINT_PUBLIC_KEY_LENGTH],
) -> SocketAddr {
    let start = &PRIVATE_NETWORK_START;
    build_address(INNER_ADDRESS_DOMAIN, start, endpoint_public_key)
}

#[must_use]
pub fn courier_place_of(
    courier_public_key: &[u8; COURIER_PUBLIC_KEY_LENGTH],
) -> SocketAddr {
    let start = &COURIER_NETWORK_START;
    build_address(COURIER_PLACE_DOMAIN, start, courier_public_key)
}

#[must_use]
pub fn is_courier_place(place: SocketAddr) -> bool {
    match place.ip() {
        IpAddr::V4(_) => false,
        IpAddr::V6(ip) => ip.octets().starts_with(&COURIER_NETWORK_START),
    }
}

fn build_address(
    domain: &[u8],
    start: &[u8],
    public_key: &[u8],
) -> SocketAddr {
    let mut digest = Sha256::new();
    digest.update(domain);
    digest.update(public_key);
    let fingerprint: [u8; 32] = digest.finalize().into();

    let mut octets = [0; INNER_ADDRESS_LENGTH];
    octets.copy_from_slice(&fingerprint[..INNER_ADDRESS_LENGTH]);
    octets[..start.len()].copy_from_slice(start);
    SocketAddr::from((Ipv6Addr::from(octets), INNER_PORT))
}
