use agon_modules::devices::read_remote_key;
use proptest::prelude::*;

use crate::link::any_secret::any_secret;
use crate::link::link_encryption_properties::device_setup::{
    accept_as_device, dial_as_device, public_key_of,
};
use crate::link::link_encryption_properties::link_lab::{
    HANDSHAKE_CASES, LAB_PROTOCOL, build_runtime, can_link, meet,
};
use crate::link::link_encryption_properties::stranger_setup::{
    QUANTUM_SAFE, accept_as_stranger, borrowed_identity, dial_as_stranger,
    own_identity,
};

proptest! {
    #![proptest_config(ProptestConfig::with_cases(HANDSHAKE_CASES))]

    #[test]
    fn test_configure_dialing_property_each_side_learns_the_real_other(
        laptop_secret in any_secret(),
        home_secret in any_secret(),
    ) {
        let dialing = dial_as_device(&laptop_secret, &home_secret)?;
        let accepting = accept_as_device(&home_secret, LAB_PROTOCOL)?;

        let meeting = build_runtime()?.block_on(meet(dialing, accepting))?;

        let (from_laptop, from_home) = meeting
            .link
            .ok_or_else(|| TestCaseError::fail("no link"))?;
        prop_assert_eq!(
            read_remote_key(&from_laptop)?,
            public_key_of(&home_secret),
        );
        prop_assert_eq!(
            read_remote_key(&from_home)?,
            public_key_of(&laptop_secret),
        );
    }

    #[test]
    fn test_configure_dialing_property_another_device_is_refused(
        laptop_secret in any_secret(),
        dialed_secret in any_secret(),
        impostor_secret in any_secret(),
    ) {
        prop_assume!(dialed_secret != impostor_secret);
        let dialing = dial_as_device(&laptop_secret, &dialed_secret)?;
        let accepting = accept_as_device(&impostor_secret, LAB_PROTOCOL)?;

        prop_assert!(!can_link(dialing, accepting)?);
    }

    #[test]
    fn test_configure_dialing_property_a_shown_key_without_its_secret_fails(
        laptop_secret in any_secret(),
        dialed_secret in any_secret(),
        thief_secret in any_secret(),
    ) {
        prop_assume!(dialed_secret != thief_secret);
        let dialing = dial_as_device(&laptop_secret, &dialed_secret)?;
        let accepting = accept_as_stranger(
            borrowed_identity(&dialed_secret, &thief_secret)?,
            vec![QUANTUM_SAFE],
        )?;

        prop_assert!(!can_link(dialing, accepting)?);
    }

    #[test]
    fn test_configure_accepting_property_a_caller_must_prove_its_key(
        home_secret in any_secret(),
        caller_secret in any_secret(),
        thief_secret in any_secret(),
        shows_a_key in any::<bool>(),
    ) {
        prop_assume!(caller_secret != thief_secret);
        let identity = if shows_a_key {
            Some(borrowed_identity(&caller_secret, &thief_secret)?)
        } else {
            None
        };
        let dialing = dial_as_stranger(
            identity,
            vec![QUANTUM_SAFE],
            public_key_of(&home_secret),
        )?;
        let accepting = accept_as_device(&home_secret, LAB_PROTOCOL)?;

        prop_assert!(!can_link(dialing, accepting)?);
    }

    #[test]
    fn test_configure_accepting_property_an_honest_foreign_caller_links(
        home_secret in any_secret(),
        caller_secret in any_secret(),
    ) {
        let dialing = dial_as_stranger(
            Some(own_identity(&caller_secret)?),
            vec![QUANTUM_SAFE],
            public_key_of(&home_secret),
        )?;
        let accepting = accept_as_device(&home_secret, LAB_PROTOCOL)?;

        prop_assert!(can_link(dialing, accepting)?);
    }
}
