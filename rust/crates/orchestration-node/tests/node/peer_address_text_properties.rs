use orchestration_node::server_address::{PEER_SCHEME_PREFIX, ServerAddress};
use proptest::prelude::*;

const KEY_PATTERN: &str = "[0-9a-f]{64}";
const PART_PATTERN: &str = "[a-z]{1,8}";

fn dressed_address_strategy() -> impl Strategy<Value = String> {
    let parts = (KEY_PATTERN, PART_PATTERN, 1..u16::MAX);
    parts.prop_flat_map(|(key, part, port)| {
        prop_oneof![
            Just(format!("{PEER_SCHEME_PREFIX}{part}@{key}")),
            Just(format!("{PEER_SCHEME_PREFIX}:{part}@{key}")),
            Just(format!("{PEER_SCHEME_PREFIX}{key}:{port}")),
            Just(format!("{PEER_SCHEME_PREFIX}{key}/{part}")),
            Just(format!("{PEER_SCHEME_PREFIX}{key}#{part}")),
        ]
    })
}

proptest! {
    #[test]
    fn test_parse_peer_address_property_parts_it_would_drop_are_refused(
        dressed_address in dressed_address_strategy(),
    ) {
        let parsed = ServerAddress::parse(&dressed_address);

        prop_assert!(parsed.is_err(), "{:?}", parsed);
    }
}
