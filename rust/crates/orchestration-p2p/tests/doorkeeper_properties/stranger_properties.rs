use std::slice::from_ref;

use orchestration_p2p::doorkeeper::Arrival;
use orchestration_p2p::inner_address::inner_address_of;
use orchestration_p2p::peer_error::PeerError;
use orchestration_security::error::SecurityError;
use proptest::prelude::*;

use crate::any_secret::any_secret;
use crate::station::{
    MINUTE, STATION_CASES, Station, any_packet, any_place, any_start, link,
    pair, two_stations,
};

const TIME_LENGTH: usize = 8;
const JUNK_ROUNDS: usize = 512;
const LONGEST_JUNK: usize = 1500;
const JUNK_CASES: u32 = 64;

proptest! {
    #![proptest_config(ProptestConfig::with_cases(STATION_CASES))]

    #[test]
    fn test_receive_property_a_stranger_gets_no_answer(
        (mut laptop, mut home) in two_stations(),
        stranger_secret in any_secret(),
        stranger_place in any_place(),
        packet in any_packet(),
        now in any_start(),
    ) {
        let mut stranger = Station::new(&stranger_secret, stranger_place);
        pair(&mut laptop, &mut home)?;
        link(&mut laptop, &mut home, now)?;
        stranger.doorkeeper.remember(&home.address)?;

        let greeting =
            stranger.greet(&home, now)?;
        let heard = home.hear(&greeting.datagram, stranger_place, now)?;
        let heard_as_laptop =
            home.hear(&greeting.datagram, laptop.place, now)?;
        let bare_packet = home.hear(&packet, laptop.place, now)?;

        prop_assert_eq!(heard, Arrival::Ignored);
        prop_assert_eq!(heard_as_laptop, Arrival::Ignored);
        prop_assert_eq!(bare_packet, Arrival::Ignored);
        prop_assert_eq!(home.knows_way_to(&laptop), Some(laptop.place));
    }

    #[test]
    fn test_remember_property_a_device_is_never_its_own_peer(
        (mut laptop, _home) in two_stations(),
    ) {
        let own_address = laptop.address.clone();

        let remembered = laptop.doorkeeper.remember(&own_address);

        prop_assert!(matches!(remembered, Err(PeerError::OwnAddress)));
    }

    #[test]
    fn test_remember_property_a_forgeable_key_is_refused(
        (mut laptop, home) in two_stations(),
        now in any_start(),
        has_open_door_key in any::<bool>(),
    ) {
        let mut forgeable = home.address.clone();
        if has_open_door_key {
            forgeable.door_public_key = [0; 32];
        } else {
            forgeable.endpoint_public_key = [0; 32];
        }

        let remembered = laptop.doorkeeper.remember(&forgeable);
        let greeting = laptop.doorkeeper.greet(
            &forgeable.endpoint_public_key,
            home.place,
            now,
        );

        let is_refused = matches!(
            remembered,
            Err(PeerError::Security(SecurityError::InvalidLinkKey)),
        );
        prop_assert!(is_refused);
        prop_assert!(matches!(greeting, Err(PeerError::UnknownPeer)));
    }

    #[test]
    fn test_know_only_property_the_remaining_devices_keep_their_way(
        (mut laptop, mut home) in two_stations(),
        other_secrets in prop::collection::vec(any_secret(), 1..5),
        place in any_place(),
        now in any_start(),
    ) {
        pair(&mut laptop, &mut home)?;
        let mut others = Vec::new();
        for other_secret in &other_secrets {
            let other = Station::new(other_secret, place);
            home.doorkeeper.remember(&other.address)?;
            others.push(other);
        }
        link(&mut laptop, &mut home, now)?;

        home.doorkeeper.know_only(from_ref(&laptop.address), now)?;

        prop_assert_eq!(home.knows_way_to(&laptop), Some(laptop.place));
        for other in &others {
            let greeting = home.doorkeeper.greet(&other.key(), place, now);
            prop_assert!(matches!(greeting, Err(PeerError::UnknownPeer)));
        }
    }

    #[test]
    fn test_know_only_property_a_removed_device_is_a_stranger_at_once(
        (mut laptop, mut home) in two_stations(),
        packet in any_packet(),
        now in any_start(),
        later in 1..MINUTE,
    ) {
        pair(&mut laptop, &mut home)?;
        link(&mut laptop, &mut home, now)?;
        let to_laptop = inner_address_of(&laptop.key());

        home.doorkeeper.know_only(&[], now)?;

        let now = now + later;
        let mut letters = vec![laptop.greet(&home, now)?];
        letters.extend(laptop.send(&home, &packet, now)?);
        for letter in letters {
            let heard = home.hear(&letter.datagram, laptop.place, now)?;
            prop_assert_eq!(heard, Arrival::Ignored);
        }
        prop_assert_eq!(
            home.doorkeeper.send_packet(to_laptop, &packet, now)?,
            vec![],
        );
        prop_assert_eq!(home.knows_way_to(&laptop), None);
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(JUNK_CASES))]

    #[test]
    fn test_receive_property_no_junk_is_answered_or_passed_on(
        (mut laptop, mut home) in two_stations(),
        junk in prop::collection::vec(any::<u8>(), 1..LONGEST_JUNK),
        now in any_start(),
        changes in prop::collection::vec(
            (any::<prop::sample::Index>(), 1_u8..),
            JUNK_ROUNDS,
        ),
    ) {
        pair(&mut laptop, &mut home)?;
        let mut timely_junk =
            [now.to_be_bytes().as_slice(), &junk].concat();
        let greeting =
            laptop.greet(&home, now)?;

        for (position, change) in changes {
            let mut altered = greeting.datagram.clone();
            altered[position.index(greeting.datagram.len())] ^= change;
            let changed = TIME_LENGTH + position.index(junk.len());
            timely_junk[changed] ^= change;

            let of_altered = home.hear(&altered, laptop.place, now)?;
            let of_junk = home.hear(&timely_junk, laptop.place, now)?;

            prop_assert_eq!(of_altered, Arrival::Ignored);
            prop_assert_eq!(of_junk, Arrival::Ignored);
        }
        prop_assert_eq!(home.knows_way_to(&laptop), None);
    }
}
