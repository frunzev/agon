use std::time::Duration;

use proptest::prelude::*;
use serde_json::{Value, json};

use crate::support::hardware_node::HardwareNode;
use crate::support::json_text::read_text;
use crate::support::paired_nodes::PairedNodes;
use crate::support::property_failure::fail;
use crate::support::waiting::wait_for;

const PAIRING_CASES: u32 = 2;
const RUNNER_OFF: &str = "off";
const ADDRESS_LIMIT: Duration = Duration::from_secs(30);

fn read_link(
    node: &HardwareNode,
    device_id: &str,
) -> Result<Value, TestCaseError> {
    let command = json!({ "command": "runner_link", "device_id": device_id });
    node.run(&command).map_err(fail)
}

fn find_other_address(node: &HardwareNode) -> Result<Option<()>, String> {
    let devices = node.run(&json!({ "command": "list_devices" }))?;
    let devices = devices.as_array().cloned().unwrap_or_default();
    let is_published = devices.iter().any(|device| {
        device["is_this_device"] == false
            && !device["device"]["peer_address"].is_null()
    });
    Ok(is_published.then_some(()))
}

fn start_linked_nodes() -> Result<PairedNodes, TestCaseError> {
    let nodes = PairedNodes::start(json!(RUNNER_OFF)).map_err(fail)?;
    for node in [&nodes.client, &nodes.runner] {
        wait_for(ADDRESS_LIMIT, "the other device's address", || {
            find_other_address(node)
        })
        .map_err(fail)?;
    }
    Ok(nodes)
}

fn read_own_id(node: &HardwareNode) -> Result<String, TestCaseError> {
    let devices = node.run(&json!({ "command": "list_devices" }));
    let devices = devices.map_err(fail)?;
    let devices = devices.as_array().cloned().unwrap_or_default();
    let own_device = devices
        .iter()
        .find(|device| device["is_this_device"] == true)
        .ok_or_else(|| fail("the own device is not listed"))?;
    read_text(own_device, "/device/id").map_err(fail)
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(PAIRING_CASES))]

    #[test]
    fn test_runner_link_property_a_reachable_runner_is_on_this_network(
        asking_count in 1..5,
    ) {
        let nodes = start_linked_nodes()?;

        for _ in 0..asking_count {
            let link = read_link(&nodes.client, &nodes.runner_id)?;
            prop_assert_eq!(link, json!("local_network"));
        }
    }

    #[test]
    fn test_runner_link_property_a_runner_gone_away_is_unreachable(
        asking_count in 1..3,
    ) {
        let PairedNodes {
            client,
            runner,
            runner_id,
            server: _server,
            client_data: _client_data,
            runner_data: _runner_data,
        } = start_linked_nodes()?;
        drop(runner);

        for _ in 0..asking_count {
            let link = read_link(&client, &runner_id)?;
            prop_assert_eq!(link, json!("unreachable"));
        }
    }

    #[test]
    fn test_runner_link_property_a_device_nobody_paired_is_unreachable(
        unknown_id in "[a-f0-9]{1,64}",
    ) {
        let nodes = start_linked_nodes()?;

        let link = read_link(&nodes.client, &unknown_id)?;

        prop_assert_eq!(link, json!("unreachable"));
    }

    #[test]
    fn test_runner_link_property_the_own_computer_is_always_near(
        is_runner_asking in any::<bool>(),
    ) {
        let nodes = start_linked_nodes()?;
        let asking_node = if is_runner_asking {
            &nodes.runner
        } else {
            &nodes.client
        };
        let own_id = read_own_id(asking_node)?;

        let link = read_link(asking_node, &own_id)?;

        prop_assert_eq!(link, json!("local_network"));
    }
}
