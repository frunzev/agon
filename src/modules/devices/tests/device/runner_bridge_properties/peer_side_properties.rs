use std::collections::BTreeSet;
use std::net::SocketAddr;

use proptest::prelude::*;
use serde_json::{Value, json};

use crate::device::node_runtime_properties::announcement_steps::{
    read_listed_own_address, start_with_account,
};
use crate::support::node_runtime_properties::peer_publishing::{
    read_announcement, wait_for_announcement,
};
use crate::support::property_failure::fail;

const PEER_CASES: u32 = 1;

proptest! {
    #![proptest_config(ProptestConfig::with_cases(PEER_CASES))]

    #[test]
    fn test_peer_side_open_property_restarts_keep_the_peer_key(
        restart_count in 1_usize..3,
    ) {
        let (_server, mut device) = start_with_account().map_err(fail)?;
        let first = wait_for_announcement(&device).map_err(fail)?;

        let mut keys = Vec::new();
        for _ in 0..restart_count {
            device = device.stop_and_start_again().map_err(fail)?;
            let announced = wait_for_announcement(&device).map_err(fail)?;
            keys.push(announced.endpoint_public_key);
        }

        for key in keys {
            prop_assert_eq!(key, first.endpoint_public_key);
        }
    }

    #[test]
    fn test_current_address_property_names_this_computer_only(
        _seed in any::<u8>(),
    ) {
        let (_server, device) = start_with_account().map_err(fail)?;

        let announced = wait_for_announcement(&device).map_err(fail)?;

        prop_assert!(!announced.direct_addresses.is_empty());
        for direct in &announced.direct_addresses {
            prop_assert!(direct.ip().is_loopback(), "{:?}", announced);
        }
    }

    #[test]
    fn test_peer_side_open_property_each_device_has_its_own_key(
        _seed in any::<u8>(),
    ) {
        let (_first_server, first) = start_with_account().map_err(fail)?;
        let (_second_server, second) = start_with_account().map_err(fail)?;

        let first_address = wait_for_announcement(&first).map_err(fail)?;
        let second_address = wait_for_announcement(&second).map_err(fail)?;

        prop_assert_ne!(
            first_address.endpoint_public_key,
            second_address.endpoint_public_key
        );
    }

    #[test]
    fn test_current_address_property_lists_each_address_once(
        _seed in any::<u8>(),
    ) {
        let (_server, device) = start_with_account().map_err(fail)?;

        let announced = wait_for_announcement(&device).map_err(fail)?;

        let distinct: BTreeSet<SocketAddr> =
            announced.direct_addresses.iter().copied().collect();
        prop_assert_eq!(distinct.len(), announced.direct_addresses.len());
    }

    #[test]
    fn test_peer_side_announcement_property_hides_the_publisher(
        _seed in any::<u8>(),
    ) {
        let (_server, device) = start_with_account().map_err(fail)?;
        wait_for_announcement(&device).map_err(fail)?;

        let announcement = read_announcement(&device).map_err(fail)?;

        let fields = announcement.as_object().cloned().unwrap_or_default();
        let mut names: Vec<String> = fields.keys().cloned().collect();
        names.sort();
        prop_assert_eq!(names, vec!["problem", "published_address"]);
    }

    #[test]
    fn test_peer_side_announcement_property_matches_the_listed_address(
        _seed in any::<u8>(),
    ) {
        let (_server, device) = start_with_account().map_err(fail)?;
        let announced = wait_for_announcement(&device).map_err(fail)?;

        let announcement = read_announcement(&device).map_err(fail)?;
        let listed = read_listed_own_address(&device).map_err(fail)?;

        prop_assert_eq!(&announcement["published_address"], &json!(announced));
        prop_assert_eq!(listed, json!(announced));
        prop_assert_eq!(&announcement["problem"], &Value::Null);
    }
}
