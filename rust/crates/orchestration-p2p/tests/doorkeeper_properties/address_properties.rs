use std::collections::BTreeSet;
use std::net::IpAddr;

use orchestration_p2p::inner_address::inner_address_of;
use proptest::prelude::*;

const PRIVATE_START: u8 = 0xfd;

proptest! {
    #[test]
    fn test_inner_address_of_property_is_never_a_place_on_the_internet(
        key in any::<[u8; 32]>(),
    ) {
        let inner_address = inner_address_of(&key);

        let IpAddr::V6(address) = inner_address.ip() else {
            return Err(TestCaseError::fail("not an IPv6 address"));
        };
        prop_assert_eq!(address.octets()[0], PRIVATE_START);
        prop_assert_ne!(inner_address.port(), 0);
    }

    #[test]
    fn test_inner_address_of_property_every_device_has_its_own(
        key in any::<[u8; 32]>(),
        other_key in any::<[u8; 32]>(),
    ) {
        prop_assume!(key != other_key);

        prop_assert_eq!(inner_address_of(&key), inner_address_of(&key));
        prop_assert_ne!(inner_address_of(&key), inner_address_of(&other_key));
    }

    #[test]
    fn test_inner_address_of_property_every_free_byte_tells_devices_apart(
        keys in prop::collection::btree_set(any::<[u8; 32]>(), 64),
    ) {
        for position in 1..16 {
            let mut seen_bytes = BTreeSet::new();
            for key in &keys {
                if let IpAddr::V6(address) = inner_address_of(key).ip() {
                    seen_bytes.insert(address.octets()[position]);
                }
            }
            prop_assert!(seen_bytes.len() > 1);
        }
    }
}
