use std::net::{IpAddr, SocketAddr};

use ed25519_dalek::{SigningKey, VerifyingKey};
use orchestration_core::peer_address::PeerAddress;
use orchestration_security::error::SecurityError;
use orchestration_security::peer_address_check::{
    DIRECT_ADDRESS_LIMIT, check_peer_address,
};
use proptest::prelude::*;
use x25519_dalek::{PublicKey, StaticSecret};

const TOP_BIT: u8 = 0x80;
const LAST_BYTE: usize = 31;
const IDENTITY_POINT_START: u8 = 1;

fn real_address() -> impl Strategy<Value = PeerAddress> {
    any::<([u8; 32], [u8; 32])>().prop_map(|(link_secret, door_secret)| {
        let link_key = SigningKey::from_bytes(&link_secret).verifying_key();
        let door_key = PublicKey::from(&StaticSecret::from(door_secret));
        PeerAddress {
            endpoint_public_key: link_key.to_bytes(),
            door_public_key: door_key.to_bytes(),
            direct_addresses: Vec::new(),
        }
    })
}

fn forgeable_endpoint_key() -> impl Strategy<Value = [u8; 32]> {
    let has_top_bit = any::<bool>();
    let is_identity = any::<bool>();
    (has_top_bit, is_identity).prop_map(|(has_top_bit, is_identity)| {
        let mut key = [0; 32];
        if is_identity {
            key[0] = IDENTITY_POINT_START;
        } else if has_top_bit {
            key[LAST_BYTE] = TOP_BIT;
        }
        key
    })
}

proptest! {
    #[test]
    fn test_check_peer_address_property_refuses_a_flood_of_places(
        real_address in real_address(),
        place in any::<(IpAddr, u16)>(),
        place_count in 0..3 * DIRECT_ADDRESS_LIMIT,
    ) {
        let address = PeerAddress {
            direct_addresses: vec![SocketAddr::from(place); place_count],
            ..real_address
        };

        let is_accepted = check_peer_address(&address).is_ok();

        prop_assert_eq!(is_accepted, place_count <= DIRECT_ADDRESS_LIMIT);
    }

    #[test]
    fn test_check_peer_address_property_only_a_usable_key_passes(
        real_address in real_address(),
        endpoint_public_key in any::<[u8; 32]>(),
    ) {
        let shown_address = PeerAddress {
            endpoint_public_key,
            ..real_address
        };
        let is_usable = VerifyingKey::from_bytes(&endpoint_public_key)
            .is_ok_and(|key| !key.is_weak());

        let verdict = check_peer_address(&shown_address);

        prop_assert_eq!(verdict.is_ok(), is_usable);
    }

    #[test]
    fn test_check_peer_address_property_refuses_a_forgeable_endpoint_key(
        real_address in real_address(),
        endpoint_public_key in forgeable_endpoint_key(),
    ) {
        let forgeable_address = PeerAddress {
            endpoint_public_key,
            ..real_address
        };

        prop_assert_eq!(
            check_peer_address(&forgeable_address),
            Err(SecurityError::InvalidLinkKey),
        );
    }

    #[test]
    fn test_check_peer_address_property_refuses_a_door_key_that_hides_nothing(
        real_address in real_address(),
        has_top_bit in any::<bool>(),
        first_byte in 0..=IDENTITY_POINT_START,
    ) {
        let mut door_public_key = [0; 32];
        door_public_key[0] = first_byte;
        door_public_key[LAST_BYTE] = if has_top_bit { TOP_BIT } else { 0 };
        let open_address = PeerAddress {
            door_public_key,
            ..real_address
        };

        prop_assert_eq!(
            check_peer_address(&open_address),
            Err(SecurityError::InvalidLinkKey),
        );
    }
}
