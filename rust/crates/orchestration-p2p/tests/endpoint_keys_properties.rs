mod any_secret;

use std::collections::BTreeSet;
use std::net::SocketAddr;

use any_secret::any_secret;
use ed25519_dalek::{SigningKey, VerifyingKey};
use orchestration_p2p::endpoint_keys::EndpointKeys;
use orchestration_p2p::endpoint_secret::EndpointSecret;
use orchestration_p2p::peer_address::PeerAddress;
use orchestration_p2p::peer_error::PeerError;
use proptest::prelude::*;
use sha2::{Digest, Sha256};
use x25519_dalek::{PublicKey, SharedSecret, StaticSecret};

const TOP_BIT: u8 = 0x80;
const LAST_BYTE: usize = 31;
const HARMLESS_LOOKING_DOOR_KEYS: [&str; 7] = [
    "0000000000000000000000000000000000000000000000000000000000000000",
    "0100000000000000000000000000000000000000000000000000000000000000",
    "e0eb7a7c3b41b8ae1656e3faf19fc46ada098deb9c32b1fd866205165f49b800",
    "5f9c95bca3508c24b1d0b1559c83ef5b04445cc4581c8e86d8224eddd09f1157",
    "ecffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff7f",
    "edffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff7f",
    "eeffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff7f",
];

fn address_of(secret: &EndpointSecret) -> PeerAddress {
    EndpointKeys::from_secret(secret).address_at(Vec::new())
}

fn written_door_key(
    shared_secret: &SharedSecret,
    sender: &PeerAddress,
    receiver: &PeerAddress,
) -> [u8; 32] {
    Sha256::new()
        .chain_update(b"agents-orchestration/door-key/1")
        .chain_update(shared_secret.as_bytes())
        .chain_update(sender.endpoint_public_key)
        .chain_update(sender.door_public_key)
        .chain_update(receiver.endpoint_public_key)
        .chain_update(receiver.door_public_key)
        .finalize()
        .into()
}

fn harmless_looking_door_key() -> impl Strategy<Value = [u8; 32]> {
    let known_key = prop::sample::select(&HARMLESS_LOOKING_DOOR_KEYS[..]);
    (known_key, any::<bool>()).prop_map(|(key_text, has_top_bit)| {
        let mut key = [0; 32];
        for (position, byte) in key.iter_mut().enumerate() {
            let digits = &key_text[position * 2..position * 2 + 2];
            *byte = u8::from_str_radix(digits, 16).unwrap_or_default();
        }
        if has_top_bit {
            key[LAST_BYTE] |= TOP_BIT;
        }
        key
    })
}

proptest! {
    #[test]
    fn test_from_secret_property_each_secret_has_its_own_lasting_keys(
        secret in any_secret(),
        other_secret in any_secret(),
    ) {
        prop_assume!(secret != other_secret);

        let address = address_of(&secret);
        let other_address = address_of(&other_secret);

        prop_assert_eq!(&address, &address_of(&secret));
        prop_assert_ne!(
            address.endpoint_public_key,
            other_address.endpoint_public_key,
        );
        prop_assert_ne!(
            address.door_public_key,
            other_address.door_public_key,
        );
        prop_assert_ne!(
            address.courier_public_key,
            other_address.courier_public_key,
        );
    }

    #[test]
    fn test_address_at_property_lists_the_places_as_given(
        secret in any_secret(),
        places in prop::collection::vec(any::<SocketAddr>(), 0..5),
    ) {
        let address = EndpointKeys::from_secret(&secret)
            .address_at(places.clone());

        prop_assert_eq!(address.direct_addresses, places);
    }

    #[test]
    fn test_from_secret_property_signing_and_door_use_separate_keys(
        secret in any_secret(),
    ) {
        let address = address_of(&secret);

        let signing_key =
            VerifyingKey::from_bytes(&address.endpoint_public_key)?;

        prop_assert_ne!(address.endpoint_public_key, *secret);
        prop_assert_ne!(address.door_public_key, *secret);
        prop_assert_ne!(
            address.door_public_key,
            signing_key.to_montgomery().to_bytes(),
        );
    }

    #[test]
    fn test_from_secret_property_the_courier_key_tells_nothing_of_the_others(
        secret in any_secret(),
    ) {
        let address = address_of(&secret);
        let written_seed = Sha256::new()
            .chain_update(b"agents-orchestration/courier-secret/1")
            .chain_update(secret.as_slice())
            .finalize()
            .into();
        let written_key = SigningKey::from_bytes(&written_seed);

        prop_assert_eq!(
            address.courier_public_key,
            written_key.verifying_key().to_bytes(),
        );
        for other_key in [address.endpoint_public_key, address.door_public_key]
        {
            prop_assert_ne!(address.courier_public_key, other_key);
        }
    }

    #[test]
    fn test_derive_door_keys_property_the_written_recipe_is_followed(
        own_secret in any_secret(),
        peer_secret in any_secret(),
    ) {
        let door_seed: [u8; 32] = Sha256::new()
            .chain_update(b"agents-orchestration/door-secret/1")
            .chain_update(own_secret.as_slice())
            .finalize()
            .into();
        let door_secret = StaticSecret::from(door_seed);
        let own = address_of(&own_secret);
        let peer = address_of(&peer_secret);
        let shared_secret =
            door_secret.diffie_hellman(&PublicKey::from(peer.door_public_key));

        let derived =
            EndpointKeys::from_secret(&own_secret).derive_door_keys(&peer)?;

        prop_assert_eq!(
            own.door_public_key,
            PublicKey::from(&door_secret).to_bytes(),
        );
        prop_assert_eq!(
            derived.sending.as_slice(),
            written_door_key(&shared_secret, &own, &peer),
        );
        prop_assert_eq!(
            derived.receiving.as_slice(),
            written_door_key(&shared_secret, &peer, &own),
        );
    }

    #[test]
    fn test_derive_door_keys_property_both_sides_agree(
        laptop_secret in any_secret(),
        home_secret in any_secret(),
    ) {
        prop_assume!(laptop_secret != home_secret);
        let laptop = EndpointKeys::from_secret(&laptop_secret);
        let home = EndpointKeys::from_secret(&home_secret);

        let of_laptop = laptop.derive_door_keys(&address_of(&home_secret))?;
        let of_home = home.derive_door_keys(&address_of(&laptop_secret))?;

        prop_assert_eq!(
            of_laptop.sending.as_slice(),
            of_home.receiving.as_slice(),
        );
        prop_assert_eq!(
            of_laptop.receiving.as_slice(),
            of_home.sending.as_slice(),
        );
    }

    #[test]
    fn test_derive_door_keys_property_every_pair_and_direction_differs(
        secrets in prop::collection::btree_set(any::<[u8; 32]>(), 3),
    ) {
        let mut door_keys = BTreeSet::new();
        let mut derived_count = 0;

        for own_secret in &secrets {
            for peer_secret in &secrets {
                if own_secret != peer_secret {
                    let own = EndpointSecret::new(*own_secret);
                    let peer = EndpointSecret::new(*peer_secret);
                    let derived = EndpointKeys::from_secret(&own)
                        .derive_door_keys(&address_of(&peer))?;
                    door_keys.insert(derived.sending.to_vec());
                    derived_count += 1;
                }
            }
        }

        prop_assert_eq!(door_keys.len(), derived_count);
    }

    #[test]
    fn test_derive_door_keys_property_a_borrowed_door_key_opens_nothing(
        own_secret in any_secret(),
        victim_secret in any_secret(),
        thief_secret in any_secret(),
    ) {
        prop_assume!(victim_secret != thief_secret);
        let own = EndpointKeys::from_secret(&own_secret);
        let victim = address_of(&victim_secret);
        let thief = PeerAddress {
            door_public_key: victim.door_public_key,
            ..address_of(&thief_secret)
        };

        let of_victim = own.derive_door_keys(&victim)?;
        let of_thief = own.derive_door_keys(&thief)?;

        prop_assert_ne!(
            of_victim.sending.as_slice(),
            of_thief.sending.as_slice(),
        );
        prop_assert_ne!(
            of_victim.receiving.as_slice(),
            of_thief.receiving.as_slice(),
        );
    }

    #[test]
    fn test_derive_door_keys_property_a_key_that_hides_nothing_is_refused(
        own_secret in any_secret(),
        peer_secret in any_secret(),
        door_public_key in harmless_looking_door_key(),
    ) {
        let peer = PeerAddress {
            door_public_key,
            ..address_of(&peer_secret)
        };

        let derived =
            EndpointKeys::from_secret(&own_secret).derive_door_keys(&peer);

        let is_refused = matches!(derived, Err(PeerError::InvalidPublicKey));
        prop_assert!(is_refused);
    }

    #[test]
    fn test_fmt_property_debug_text_never_depends_on_a_secret(
        own_secret in any_secret(),
        other_secret in any_secret(),
        peer_secret in any_secret(),
    ) {
        let own = EndpointKeys::from_secret(&own_secret);
        let other = EndpointKeys::from_secret(&other_secret);
        let peer = address_of(&peer_secret);

        let own_door_keys = own.derive_door_keys(&peer)?;
        let other_door_keys = other.derive_door_keys(&peer)?;

        prop_assert_eq!(
            format!("{own_secret:?} {own:?} {own_door_keys:?}"),
            format!("{other_secret:?} {other:?} {other_door_keys:?}"),
        );
    }
}
