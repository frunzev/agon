use proptest::prelude::*;
use proptest::sample::subsequence;

use crate::link::any_secret::any_secret;
use crate::link::link_encryption_properties::device_setup::{
    accept_as_device, dial_as_device, public_key_of,
};
use crate::link::link_encryption_properties::link_lab::{
    HANDSHAKE_CASES, LAB_PROTOCOL, can_link,
};
use crate::link::link_encryption_properties::stranger_setup::{
    CLASSICAL, KeyExchange, QUANTUM_SAFE, accept_as_stranger,
    dial_as_stranger, own_identity,
};

fn classical_exchanges() -> impl Strategy<Value = Vec<KeyExchange>> {
    subsequence(
        (0..CLASSICAL.len()).collect::<Vec<_>>(),
        1..=CLASSICAL.len(),
    )
    .prop_map(|chosen| {
        let mut exchanges = Vec::new();
        for position in chosen {
            exchanges.push(CLASSICAL[position]);
        }
        exchanges
    })
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(HANDSHAKE_CASES))]

    #[test]
    fn test_configure_accepting_property_a_breakable_exchange_is_refused(
        home_secret in any_secret(),
        caller_secret in any_secret(),
        exchanges in classical_exchanges(),
    ) {
        let dialing = dial_as_stranger(
            Some(own_identity(&caller_secret)?),
            exchanges,
            public_key_of(&home_secret),
        )?;
        let accepting = accept_as_device(&home_secret, LAB_PROTOCOL)?;

        prop_assert!(!can_link(dialing, accepting)?);
    }

    #[test]
    fn test_configure_dialing_property_a_breakable_exchange_is_refused(
        laptop_secret in any_secret(),
        home_secret in any_secret(),
        exchanges in classical_exchanges(),
    ) {
        let dialing = dial_as_device(&laptop_secret, &home_secret)?;
        let accepting =
            accept_as_stranger(own_identity(&home_secret)?, exchanges)?;

        prop_assert!(!can_link(dialing, accepting)?);
    }

    #[test]
    fn test_configure_dialing_property_the_quantum_safe_exchange_links(
        laptop_secret in any_secret(),
        home_secret in any_secret(),
        others in classical_exchanges(),
    ) {
        let dialing = dial_as_device(&laptop_secret, &home_secret)?;
        let mut exchanges = others;
        exchanges.push(QUANTUM_SAFE);
        let accepting =
            accept_as_stranger(own_identity(&home_secret)?, exchanges)?;

        prop_assert!(can_link(dialing, accepting)?);
    }
}
