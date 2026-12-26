use std::fs;

use orchestration_node::node::Node;
use orchestration_node::node_configuration::{
    IdentityStoreChoice, PeerRelayChoice,
};
use proptest::prelude::*;
use tempfile::TempDir;

use crate::support::bare_node::configure_bare_node;
use crate::support::test_device::fail;

const OFFERS_RECORD_NAME: &str = "agent-place.json";
const DAMAGED_TEXT_PATTERN: &str = "[a-z ]{1,40}";
const OPENING_CASES: u32 = 2;

proptest! {
    #![proptest_config(ProptestConfig::with_cases(OPENING_CASES))]

    #[test]
    fn test_open_property_damaged_offers_stop_before_reading_the_keychain(
        damaged_text in DAMAGED_TEXT_PATTERN
            .prop_filter("not a record", |text| text.trim() != "null"),
    ) {
        let data_directory = TempDir::new().map_err(fail)?;
        let record_path = data_directory.path().join(OFFERS_RECORD_NAME);
        fs::write(record_path, damaged_text).map_err(fail)?;
        let mut configuration = configure_bare_node(
            data_directory.path(),
            PeerRelayChoice::Disabled,
        );
        configuration.identity_store = IdentityStoreChoice::Keychain;

        let opened = Node::open(&configuration);

        prop_assert!(opened.is_err());
    }
}
