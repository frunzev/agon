use orchestration_node::node_error::NodeError;
use orchestration_node::server_address::ServerAddress;
use proptest::collection::vec;
use proptest::prelude::*;

use crate::node_access_properties::access_node::{
    ACCESS_CASES, remember_address,
};
use crate::node_access_properties::node_setup::open_node_in_new_folder;
use crate::support::address_strategies::server_address_strategy;
use crate::support::group_strategies::group_strategy;
use crate::support::test_device::fail;

const MOST_GROUPS: usize = 4;

proptest! {
    #![proptest_config(ProptestConfig::with_cases(ACCESS_CASES))]

    #[test]
    fn test_find_current_server_address_property_is_the_active_server(
        recorded in server_address_strategy(),
        groups in vec(group_strategy(), 1..MOST_GROUPS),
    ) {
        let (_data_directory, node) = open_node_in_new_folder()?;
        remember_address(&node, &recorded)?;

        for group in &groups {
            node.remember_server_group(group).map_err(fail)?;

            let current = node.find_current_server_address().map_err(fail)?;

            let active_member = group.members_active_first()[0];
            let active_address = active_member.address.clone();
            prop_assert_eq!(current, ServerAddress::Peer(active_address));
        }
    }

    #[test]
    fn test_find_current_server_address_property_alone_is_the_recorded_one(
        recorded in server_address_strategy(),
    ) {
        let (_data_directory, node) = open_node_in_new_folder()?;
        remember_address(&node, &recorded)?;

        let current = node.find_current_server_address().map_err(fail)?;

        prop_assert_eq!(current, recorded);
    }

    #[test]
    fn test_find_current_server_address_property_needs_an_app_server(
        group in group_strategy(),
    ) {
        let (_data_directory, node) = open_node_in_new_folder()?;
        node.remember_server_group(&group).map_err(fail)?;

        let current = node.find_current_server_address();

        prop_assert!(matches!(current, Err(NodeError::NoAppServer)));
    }
}
