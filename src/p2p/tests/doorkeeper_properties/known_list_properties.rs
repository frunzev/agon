use orchestration_p2p::doorkeeper::Arrival;
use orchestration_p2p::endpoint_keys::EndpointKeys;
use orchestration_p2p::peer_error::PeerError;
use orchestration_security::error::SecurityError;
use proptest::prelude::*;
use proptest::sample::Index;

use crate::any_secret::any_secret;
use crate::station::{
    STATION_CASES, Station, any_place, any_start, link, pair, two_stations,
};

proptest! {
    #![proptest_config(ProptestConfig::with_cases(STATION_CASES))]

    #[test]
    fn test_know_only_property_a_bad_entry_shuts_out_nobody_else(
        (mut home, _laptop) in two_stations(),
        good_secrets in prop::collection::vec(any_secret(), 1..6),
        place in any_place(),
        bad_position in any::<Index>(),
        has_bad_door_key in any::<bool>(),
        now in any_start(),
    ) {
        let mut listed = Vec::new();
        for good_secret in &good_secrets {
            listed.push(Station::new(good_secret, place).address);
        }
        let good_entries = listed.clone();
        let mut bad_entry = home.address.clone();
        if has_bad_door_key {
            bad_entry.door_public_key = [0; 32];
        }
        listed.insert(bad_position.index(listed.len() + 1), bad_entry);

        let outcome = home.doorkeeper.know_only(&listed, now);

        prop_assert!(outcome.is_err());
        for good_entry in good_entries {
            let key = good_entry.endpoint_public_key;
            prop_assert!(home.doorkeeper.greet(&key, place, now).is_ok());
        }
    }

    #[test]
    fn test_know_only_property_nobody_takes_the_place_of_a_listed_device(
        (mut laptop, mut home) in two_stations(),
        thief_secret in any_secret(),
        now in any_start(),
    ) {
        let thief = Station::new(&thief_secret, laptop.place);
        prop_assume!(thief.key() != laptop.key());
        laptop.doorkeeper.remember(&home.address)?;
        let mut claim = laptop.address.clone();
        claim.door_public_key = thief.address.door_public_key;

        let entries = [laptop.address.clone(), claim];
        let outcome = home.doorkeeper.know_only(&entries, now);
        link(&mut laptop, &mut home, now)?;

        prop_assert!(matches!(outcome, Err(PeerError::RepeatedPeer)));
        prop_assert_eq!(home.knows_way_to(&laptop), Some(laptop.place));
    }

    #[test]
    fn test_know_only_property_a_device_listed_badly_is_no_longer_known(
        (mut laptop, mut home) in two_stations(),
        now in any_start(),
    ) {
        pair(&mut laptop, &mut home)?;
        link(&mut laptop, &mut home, now)?;
        let mut bad_entry = laptop.address.clone();
        bad_entry.door_public_key = [0; 32];

        let outcome = home.doorkeeper.know_only(&[bad_entry], now);

        let is_named = matches!(
            outcome,
            Err(PeerError::Security(SecurityError::InvalidLinkKey)),
        );
        prop_assert!(is_named);
        prop_assert_eq!(home.knows_way_to(&laptop), None);
        prop_assert_eq!(home.doorkeeper.known_addresses(), vec![]);
    }

    #[test]
    fn test_remember_property_a_new_door_key_ends_the_old_one(
        (mut laptop, mut home) in two_stations(),
        other_secret in any_secret(),
        now in any_start(),
    ) {
        pair(&mut laptop, &mut home)?;
        let other = EndpointKeys::from_secret(&other_secret);
        let mut renewed = laptop.address.clone();
        renewed.door_public_key = other.address_at(vec![]).door_public_key;
        let old_door_key = laptop.address.door_public_key;
        prop_assume!(renewed.door_public_key != old_door_key);
        let greeting = laptop.greet(&home, now)?;

        home.doorkeeper.remember(&renewed)?;

        let heard = home.hear(&greeting.datagram, laptop.place, now)?;
        let reply = home.greet(&laptop, now)?;
        prop_assert_eq!(heard, Arrival::Ignored);
        prop_assert_eq!(
            laptop.hear(&reply.datagram, home.place, now)?,
            Arrival::Ignored,
        );
    }
}
