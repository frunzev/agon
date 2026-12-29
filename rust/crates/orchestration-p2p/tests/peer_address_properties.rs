mod any_secret;

use std::net::{IpAddr, SocketAddr};

use any_secret::any_secret;
use orchestration_p2p::endpoint_keys::EndpointKeys;
use orchestration_p2p::peer_address::PeerAddress;
use orchestration_security::peer_address_check::check_peer_address;
use proptest::prelude::*;

const DIRECT_ADDRESS_COUNT_LIMIT: usize = 8;

fn arbitrary_places() -> impl Strategy<Value = Vec<SocketAddr>> {
    let place = any::<(IpAddr, u16)>().prop_map(SocketAddr::from);
    prop::collection::vec(place, 0..DIRECT_ADDRESS_COUNT_LIMIT)
}

fn arbitrary_peer_address() -> impl Strategy<Value = PeerAddress> {
    (any::<[[u8; 32]; 3]>(), arbitrary_places()).prop_map(
        |(public_keys, direct_addresses)| {
            let [endpoint_public_key, door_public_key, courier_public_key] =
                public_keys;
            PeerAddress {
                endpoint_public_key,
                door_public_key,
                courier_public_key,
                direct_addresses,
            }
        },
    )
}

proptest! {
    #[test]
    fn test_peer_address_property_round_trips_through_json(
        peer_address in arbitrary_peer_address(),
    ) {
        let encoded_address = serde_json::to_string(&peer_address)?;

        let decoded_address: PeerAddress =
            serde_json::from_str(&encoded_address)?;

        prop_assert_eq!(decoded_address, peer_address);
    }

    #[test]
    fn test_peer_address_property_rejects_arbitrary_json_without_panic(
        arbitrary_text in ".{0,64}",
    ) {
        let decoding_outcome =
            serde_json::from_str::<PeerAddress>(&arbitrary_text);

        prop_assert!(decoding_outcome.is_err());
    }

    #[test]
    fn test_check_peer_address_property_accepts_every_real_device(
        secret in any_secret(),
        places in arbitrary_places(),
    ) {
        let address = EndpointKeys::from_secret(&secret).address_at(places);

        prop_assert!(check_peer_address(&address).is_ok());
    }

    #[test]
    fn test_check_peer_address_property_an_accepted_address_can_be_used(
        own_secret in any_secret(),
        peer_address in arbitrary_peer_address(),
    ) {
        let own_keys = EndpointKeys::from_secret(&own_secret);

        if check_peer_address(&peer_address).is_ok() {
            prop_assert!(own_keys.derive_door_keys(&peer_address).is_ok());
        }
    }
}
