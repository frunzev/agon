use orchestration_core::peer_address::{NO_COURIER, PeerAddress};
use orchestration_node::server_address::ServerAddress;
use proptest::prelude::*;

use crate::support::peer_samples::any_peer_address;

const DOOR_FIELD: &str = "door=";
const COURIER_FIELD: &str = "courier=";
const KEY_TEXT_LENGTH: usize = 64;
const NO_KEY: [u8; 32] = [0; 32];

fn write_text(address: &PeerAddress) -> String {
    ServerAddress::Peer(address.clone()).to_string()
}

fn write_door(address: &PeerAddress) -> String {
    format!("{DOOR_FIELD}{}", hex::encode(address.door_public_key))
}

fn write_courier(address: &PeerAddress) -> String {
    let courier_key = hex::encode(address.courier_public_key);
    format!("&{COURIER_FIELD}{courier_key}")
}

fn is_refused(text: &str) -> bool {
    ServerAddress::parse(text).is_err()
}

proptest! {
    #[test]
    fn test_parse_peer_address_property_a_written_address_reads_back_whole(
        address in any_peer_address(),
    ) {
        let parsed = ServerAddress::parse(&write_text(&address)).ok();

        prop_assert_eq!(parsed, Some(ServerAddress::Peer(address)));
    }

    #[test]
    fn test_parse_peer_address_property_no_door_key_is_refused(
        address in any_peer_address(),
    ) {
        let without_door =
            write_text(&address).replacen(&write_door(&address), "", 1);

        prop_assert!(is_refused(&without_door), "{without_door}");
    }

    #[test]
    fn test_parse_peer_address_property_a_second_door_key_is_refused(
        address in any_peer_address(),
        other in any_peer_address(),
    ) {
        let doubled =
            format!("{}&{}", write_text(&address), write_door(&other));

        prop_assert!(is_refused(&doubled), "{doubled}");
    }

    #[test]
    fn test_parse_peer_address_property_a_link_may_name_no_courier(
        address in any_peer_address(),
    ) {
        let earlier_text =
            write_text(&address).replacen(&write_courier(&address), "", 1);
        let without_courier = PeerAddress {
            courier_public_key: NO_COURIER,
            ..address
        };

        prop_assert_eq!(&write_text(&without_courier), &earlier_text);
        prop_assert_eq!(
            ServerAddress::parse(&earlier_text).ok(),
            Some(ServerAddress::Peer(without_courier)),
        );
    }

    #[test]
    fn test_parse_peer_address_property_a_second_or_cut_courier_is_refused(
        address in any_peer_address(),
        other in any_peer_address(),
        kept_length in 0..KEY_TEXT_LENGTH,
    ) {
        let text = write_text(&address);
        let courier = write_courier(&address);
        let cut_courier = &courier[..COURIER_FIELD.len() + 1 + kept_length];

        let doubled = format!("{text}{}", write_courier(&other));
        let cut = text.replacen(&courier, cut_courier, 1);

        prop_assert!(is_refused(&doubled), "{doubled}");
        prop_assert!(is_refused(&cut), "{cut}");
    }

    #[test]
    fn test_parse_peer_address_property_a_damaged_door_key_is_refused(
        address in any_peer_address(),
        kept_length in 0..KEY_TEXT_LENGTH,
    ) {
        let door = write_door(&address);
        let cut_door = &door[..DOOR_FIELD.len() + kept_length];
        let empty_door = PeerAddress {
            door_public_key: NO_KEY,
            ..address.clone()
        };
        let cut = write_text(&address).replacen(&door, cut_door, 1);

        prop_assert!(is_refused(&cut), "{cut}");
        prop_assert!(is_refused(&write_text(&empty_door)));
    }
}
