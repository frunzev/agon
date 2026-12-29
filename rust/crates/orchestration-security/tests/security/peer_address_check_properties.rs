use std::net::{IpAddr, SocketAddr};

use ed25519_dalek::{SigningKey, VerifyingKey};
use orchestration_core::peer_address::{NO_COURIER, PeerAddress};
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
    any::<[[u8; 32]; 3]>().prop_map(|secrets| {
        let [link_secret, door_secret, courier_secret] = secrets;
        let link_key = SigningKey::from_bytes(&link_secret).verifying_key();
        let door_key = PublicKey::from(&StaticSecret::from(door_secret));
        let courier_key =
            SigningKey::from_bytes(&courier_secret).verifying_key();
        PeerAddress {
            endpoint_public_key: link_key.to_bytes(),
            door_public_key: door_key.to_bytes(),
            courier_public_key: courier_key.to_bytes(),
            direct_addresses: Vec::new(),
        }
    })
}

fn replace_key(
    address: PeerAddress,
    public_key: [u8; 32],
    is_of_courier: bool,
) -> PeerAddress {
    if is_of_courier {
        PeerAddress {
            courier_public_key: public_key,
            ..address
        }
    } else {
        PeerAddress {
            endpoint_public_key: public_key,
            ..address
        }
    }
}

fn forgeable_key() -> impl Strategy<Value = [u8; 32]> {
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
        public_key in any::<[u8; 32]>(),
        is_of_courier in any::<bool>(),
    ) {
        let shown_address = replace_key(real_address, public_key, is_of_courier);
        let is_usable = VerifyingKey::from_bytes(&public_key)
            .is_ok_and(|key| !key.is_weak());

        let verdict = check_peer_address(&shown_address);

        prop_assert_eq!(verdict.is_ok(), is_usable);
    }

    #[test]
    fn test_check_peer_address_property_refuses_a_forgeable_key(
        real_address in real_address(),
        public_key in forgeable_key(),
        is_of_courier in any::<bool>(),
    ) {
        prop_assume!(!is_of_courier || public_key != NO_COURIER);
        let forgeable_address =
            replace_key(real_address, public_key, is_of_courier);

        prop_assert_eq!(
            check_peer_address(&forgeable_address),
            Err(SecurityError::InvalidLinkKey),
        );
    }

    #[test]
    fn test_check_peer_address_property_a_device_may_have_no_courier(
        real_address in real_address(),
    ) {
        let address = PeerAddress {
            courier_public_key: NO_COURIER,
            ..real_address
        };

        prop_assert_eq!(check_peer_address(&address), Ok(()));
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
