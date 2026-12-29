use std::collections::BTreeSet;

use orchestration_core::peer_address::{NO_COURIER, PeerAddress};
use orchestration_security::server_tag::{
    generate_server_tag, is_server_tag_of,
};
use proptest::prelude::*;

const MOST_TAGS: usize = 20;
const TAG_LENGTH: usize = 128;

fn any_server() -> impl Strategy<Value = PeerAddress> {
    any::<([u8; 32], [u8; 32])>().prop_map(|(endpoint_key, door_key)| {
        PeerAddress {
            endpoint_public_key: endpoint_key,
            door_public_key: door_key,
            courier_public_key: NO_COURIER,
            direct_addresses: Vec::new(),
        }
    })
}

fn generate_tag(server: &PeerAddress) -> Result<String, TestCaseError> {
    generate_server_tag(server)
        .map_err(|problem| TestCaseError::fail(problem.to_string()))
}

proptest! {
    #[test]
    fn test_is_server_tag_of_property_only_both_own_keys_match(
        server in any_server(),
        stranger in any_server(),
    ) {
        prop_assume!(server != stranger);
        let half_known = PeerAddress {
            door_public_key: stranger.door_public_key,
            ..server.clone()
        };

        let tag = generate_tag(&server)?;

        prop_assert!(is_server_tag_of(&tag, &server));
        prop_assert!(!is_server_tag_of(&tag, &stranger));
        prop_assert!(!is_server_tag_of(&tag, &half_known));
    }

    #[test]
    fn test_generate_server_tag_property_tags_share_nothing(
        server in any_server(),
        tag_count in 2..=MOST_TAGS,
    ) {
        let endpoint_text = hex::encode(server.endpoint_public_key);
        let door_text = hex::encode(server.door_public_key);
        let mut halves = BTreeSet::new();

        for _ in 0..tag_count {
            let tag = generate_tag(&server)?;
            prop_assert_eq!(tag.len(), TAG_LENGTH);
            prop_assert!(!tag.contains(&endpoint_text));
            prop_assert!(!tag.contains(&door_text));
            let (nonce, digest) = tag.split_at(TAG_LENGTH / 2);
            halves.insert(nonce.to_owned());
            halves.insert(digest.to_owned());
        }

        prop_assert_eq!(halves.len(), 2 * tag_count);
    }

    #[test]
    fn test_is_server_tag_of_property_a_changed_tag_never_matches(
        server in any_server(),
        position in 0..TAG_LENGTH,
        kept_length in 0..TAG_LENGTH,
        hostile_text in "\\PC{0,140}",
    ) {
        let tag = generate_tag(&server)?;
        let mut changed_symbols = Vec::from_iter(tag.chars());
        let was_zero = changed_symbols[position] == '0';
        changed_symbols[position] = if was_zero { '1' } else { '0' };
        let changed_tag = String::from_iter(changed_symbols);

        prop_assert!(!is_server_tag_of(&changed_tag, &server));
        prop_assert!(!is_server_tag_of(&tag[..kept_length], &server));
        prop_assert!(!is_server_tag_of(&hostile_text, &server));
    }
}
