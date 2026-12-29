use std::fs;

use orchestration_node::link_network::settle_network_reach;
use orchestration_p2p::surroundings::NetworkReach;
use proptest::prelude::*;
use serde_json::{Value, json};
use tempfile::TempDir;

use crate::link_properties::own_computer_node::OwnComputerNode;
use crate::support::property_failure::fail;

const NODE_CASES: u32 = 6;
const MOST_CHOICES: usize = 5;
const REACH_FILE_NAME: &str = "network-reach.json";

fn any_reach_name() -> impl Strategy<Value = &'static str> {
    prop_oneof![Just("any_network"), Just("same_network_only")]
}

fn read_reach(node: &OwnComputerNode) -> Result<Value, TestCaseError> {
    node.run(&json!({ "command": "network_reach" }))
        .map_err(fail)
}

fn choose_reach(node: &OwnComputerNode, reach: &str) -> Result<Value, String> {
    node.run(&json!({ "command": "choose_network_reach", "reach": reach }))
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(NODE_CASES))]

    #[test]
    fn test_choose_network_reach_property_the_last_choice_outlives_a_restart(
        choices in prop::collection::vec(any_reach_name(), 0..MOST_CHOICES),
    ) {
        let node = OwnComputerNode::start().map_err(fail)?;
        for reach in &choices {
            let reply = choose_reach(&node, reach).map_err(fail)?;
            prop_assert_eq!(reply, Value::Null);
            prop_assert_eq!(read_reach(&node)?, json!(reach));
        }

        let restarted_node = node.restart().map_err(fail)?;

        let expected = choices.last().copied().unwrap_or("same_network_only");
        prop_assert_eq!(read_reach(&restarted_node)?, json!(expected));
    }

    #[test]
    fn test_choose_network_reach_property_an_unknown_choice_changes_nothing(
        earlier_choice in any_reach_name(),
        unknown_choice in "[a-z_]{0,20}",
    ) {
        prop_assume!(unknown_choice != "any_network");
        prop_assume!(unknown_choice != "same_network_only");
        let node = OwnComputerNode::start().map_err(fail)?;
        choose_reach(&node, earlier_choice).map_err(fail)?;

        let refusal = choose_reach(&node, &unknown_choice);

        prop_assert!(refusal.is_err());
        prop_assert_eq!(read_reach(&node)?, json!(earlier_choice));
    }

    #[test]
    fn test_choose_network_reach_property_forgetting_the_account_keeps_it(
        chosen_reach in any_reach_name(),
    ) {
        let node = OwnComputerNode::start().map_err(fail)?;
        choose_reach(&node, chosen_reach).map_err(fail)?;

        node.run(&json!({ "command": "forget_this_device" })).map_err(fail)?;

        prop_assert_eq!(read_reach(&node)?, json!(chosen_reach));
    }
}

proptest! {
    #[test]
    fn test_read_network_reach_property_a_damaged_choice_never_opens_up(
        damaged_choice in prop::collection::vec(any::<u8>(), 0..64),
        has_account in any::<bool>(),
    ) {
        let directory = TempDir::new()?;
        let reach_path = directory.path().join(REACH_FILE_NAME);
        fs::write(&reach_path, &damaged_choice)?;

        let reach = settle_network_reach(&reach_path, has_account);

        prop_assert_eq!(reach, NetworkReach::SameNetworkOnly);
    }

    #[test]
    fn test_settle_network_reach_property_only_an_earlier_device_starts_open(
        had_account in any::<bool>(),
        account_states in prop::collection::vec(any::<bool>(), 0..4),
    ) {
        let directory = TempDir::new()?;
        let reach_path = directory.path().join(REACH_FILE_NAME);
        let expected = if had_account {
            NetworkReach::AnyNetwork
        } else {
            NetworkReach::SameNetworkOnly
        };

        let first_reach = settle_network_reach(&reach_path, had_account);

        prop_assert_eq!(first_reach, expected);
        for has_account in account_states {
            let later_reach = settle_network_reach(&reach_path, has_account);
            prop_assert_eq!(later_reach, expected);
        }
    }

    #[test]
    fn test_settle_network_reach_property_a_choice_stays(
        chosen_reach in any_reach_name(),
        has_account in any::<bool>(),
    ) {
        let directory = TempDir::new()?;
        let reach_path = directory.path().join(REACH_FILE_NAME);
        fs::write(&reach_path, json!(chosen_reach).to_string())?;

        let reach = settle_network_reach(&reach_path, has_account);

        prop_assert_eq!(serde_json::to_value(reach)?, json!(chosen_reach));
    }
}
