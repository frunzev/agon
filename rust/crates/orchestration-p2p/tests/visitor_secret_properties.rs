mod any_secret;

use std::net::SocketAddr;

use any_secret::any_secret;
use aws_lc_rs::hmac::{HMAC_SHA512, Key, sign};
use orchestration_p2p::endpoint_keys::EndpointKeys;
use orchestration_p2p::peer_address::PeerAddress;
use orchestration_p2p::visitor_secret::derive_visitor_secret;
use orchestration_security::pairing::PairingCode;
use proptest::prelude::*;

const SLOW_DERIVATION_CASES: u32 = 16;
const CODE_PATTERN: &str = "[0-9A-HJKMNP-TV-Z]{10}";
const CODE_LENGTH: usize = 10;
const INDEPENDENT_CASES: u32 = 3;
const STRETCHING_ROUNDS: u32 = 220_000;
const VISITOR_DOMAIN: &[u8] = b"agents-orchestration/visitor-secret/1";
const FIRST_BLOCK: &[u8] = &[0, 0, 0, 1];

fn any_server() -> impl Strategy<Value = PeerAddress> {
    any_secret().prop_map(|secret| {
        EndpointKeys::from_secret(&secret).address_at(Vec::new())
    })
}

fn stretch_independently(symbols: &str, salt: &[u8]) -> [u8; 32] {
    let key = Key::new(HMAC_SHA512, symbols.as_bytes());
    let mut round_tag = sign(&key, &[salt, FIRST_BLOCK].concat());
    let mut stretched = [0; 32];
    for round in 0..STRETCHING_ROUNDS {
        if round > 0 {
            round_tag = sign(&key, round_tag.as_ref());
        }
        for (byte, tag_byte) in stretched.iter_mut().zip(round_tag.as_ref()) {
            *byte ^= tag_byte;
        }
    }
    stretched
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(INDEPENDENT_CASES))]

    #[test]
    fn test_derive_visitor_secret_property_guessing_costs_all_rounds(
        symbols in CODE_PATTERN,
        server in any_server(),
    ) {
        let salt = [
            VISITOR_DOMAIN,
            &server.endpoint_public_key,
            &server.door_public_key,
        ]
        .concat();

        let secret =
            derive_visitor_secret(&PairingCode::parse(&symbols)?, &server);

        prop_assert_eq!(*secret, stretch_independently(&symbols, &salt));
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(SLOW_DERIVATION_CASES))]

    #[test]
    fn test_derive_visitor_secret_property_both_sides_find_the_same(
        symbols in CODE_PATTERN,
        server in any_server(),
        places in prop::collection::vec(any::<SocketAddr>(), 0..4),
    ) {
        let shown_code = PairingCode::parse(&symbols)?;
        let typed_code = PairingCode::parse(
            &shown_code.display().to_ascii_lowercase(),
        )?;
        let mut told_server = server.clone();
        told_server.direct_addresses = places;

        let expected = derive_visitor_secret(&shown_code, &server);

        prop_assert_eq!(
            derive_visitor_secret(&typed_code, &told_server),
            expected,
        );
    }

    #[test]
    fn test_derive_visitor_secret_property_one_other_symbol_changes_it(
        symbols in CODE_PATTERN,
        position in 0..CODE_LENGTH,
        server in any_server(),
    ) {
        let mut other_symbols = symbols.clone().into_bytes();
        other_symbols[position] =
            if other_symbols[position] == b'0' { b'1' } else { b'0' };
        let other_symbols = String::from_utf8(other_symbols)?;

        let secret =
            derive_visitor_secret(&PairingCode::parse(&symbols)?, &server);
        let other_secret = derive_visitor_secret(
            &PairingCode::parse(&other_symbols)?,
            &server,
        );

        prop_assert_ne!(secret, other_secret);
    }

    #[test]
    fn test_derive_visitor_secret_property_each_server_has_its_own(
        symbols in CODE_PATTERN,
        server in any_server(),
        other_server in any_server(),
        shares_endpoint_key in any::<bool>(),
    ) {
        prop_assume!(server != other_server);
        let code = PairingCode::parse(&symbols)?;
        let mut half_same_server = server.clone();
        if shares_endpoint_key {
            half_same_server.door_public_key = other_server.door_public_key;
        } else {
            half_same_server.endpoint_public_key =
                other_server.endpoint_public_key;
        }

        prop_assert_ne!(
            derive_visitor_secret(&code, &server),
            derive_visitor_secret(&code, &half_same_server),
        );
    }

    #[test]
    fn test_derive_visitor_secret_property_the_code_cannot_be_read_from_it(
        symbols in CODE_PATTERN,
        server in any_server(),
    ) {
        let code = PairingCode::parse(&symbols)?;

        let secret = derive_visitor_secret(&code, &server);

        let is_readable = secret
            .windows(CODE_LENGTH)
            .any(|part| part == symbols.as_bytes());
        prop_assert!(!is_readable);
        prop_assert_ne!(*secret, [0; 32]);
    }
}
