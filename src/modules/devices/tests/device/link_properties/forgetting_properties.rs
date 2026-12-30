use proptest::prelude::*;
use serde_json::json;

use crate::device::link_properties::own_computer_node::OwnComputerNode;
use crate::device::link_properties::pairing_steps::{
    count_devices, pair, start_host,
};
use crate::support::property_failure::fail;

const FORGETTING_CASES: u32 = 2;

proptest! {
    #![proptest_config(ProptestConfig::with_cases(FORGETTING_CASES))]

    #[test]
    fn test_renew_link_point_property_a_device_that_forgot_can_join_again(
        restarts in 0..2_usize,
    ) {
        let first_host = start_host().map_err(fail)?;
        let second_host = start_host().map_err(fail)?;
        let mut device = OwnComputerNode::start().map_err(fail)?;
        pair(&first_host, &device).map_err(fail)?;

        device
            .run(&json!({ "command": "forget_this_device" }))
            .map_err(fail)?;
        pair(&second_host, &device).map_err(fail)?;
        for _restart in 0..=restarts {
            device = device.restart().map_err(fail)?;
        }

        prop_assert_eq!(count_devices(&device), Ok(2));
    }
}
