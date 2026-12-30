use proptest::prelude::*;
use serde_json::json;

use crate::support::command_strategies::arbitrary_command_strategy;
use crate::support::property_failure::fail;
use crate::support::test_device::TestDevice;

const STOPPING_CASES: u32 = 4;
const MOST_STOPS: usize = 3;
const STOPPED_NODE: &str = "the node has stopped";

proptest! {
    #![proptest_config(ProptestConfig::with_cases(STOPPING_CASES))]

    #[test]
    fn test_node_runtime_stop_property_no_later_command_is_carried_out(
        stop_count in 1..=MOST_STOPS,
        command in arbitrary_command_strategy(),
    ) {
        let device = TestDevice::start().map_err(fail)?;

        for _ in 0..stop_count {
            device.runtime.stop();
        }

        let reply = device.send(&command);
        prop_assert_eq!(reply, json!({ "error": STOPPED_NODE }));
    }
}
