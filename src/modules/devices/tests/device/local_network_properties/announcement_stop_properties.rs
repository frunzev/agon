use proptest::prelude::*;
use serde_json::json;

use crate::device::local_network_properties::server_announcement_properties::watch_hosted_announcement;
use crate::keep_backup::device::hosting_properties::local_announcements::{
    AnnouncedHosting, host_and_watch,
};
use crate::support::hosting_properties::hosting_desk::heavy_cases;
use crate::support::hosting_steps::start_hosting_device;
use crate::support::property_failure::fail;

proptest! {
    #![proptest_config(heavy_cases(1))]

    #[test]
    fn test_server_announcement_stop_property_a_stopped_node_says_goodbye(
        _round in 0_u8..1,
    ) {
        let AnnouncedHosting { hosting, watch, announced } =
            host_and_watch().map_err(fail)?;

        let _stopped = hosting.device.stop();

        let withdrawn = watch.wait_for_withdrawal(&announced.full_name);
        prop_assert_eq!(withdrawn, Ok(()));
    }

    #[test]
    fn test_server_announcement_stop_property_forgetting_says_goodbye(
        _round in 0_u8..1,
    ) {
        let AnnouncedHosting { hosting, watch, announced } =
            host_and_watch().map_err(fail)?;

        hosting
            .device
            .run(&json!({ "command": "forget_this_device" }))
            .map_err(fail)?;

        let withdrawn = watch.wait_for_withdrawal(&announced.full_name);
        prop_assert_eq!(withdrawn, Ok(()));
    }

    #[test]
    fn test_server_announcement_stop_property_a_restart_announces_again(
        _round in 0_u8..1,
    ) {
        let mut hosting = start_hosting_device().map_err(fail)?;
        let before = watch_hosted_announcement(&hosting).map_err(fail)?;

        hosting.device =
            hosting.device.stop_and_start_again().map_err(fail)?;

        let after = watch_hosted_announcement(&hosting).map_err(fail)?;
        prop_assert_ne!(after.full_name, before.full_name);
        prop_assert_ne!(after.properties, before.properties);
    }
}
