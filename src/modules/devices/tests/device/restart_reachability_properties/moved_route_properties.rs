use proptest::prelude::*;
use serde_json::Value;

use crate::device::restart_reachability_properties::restart_support::{
    restart_the_active, restart_with_the_port_taken, retry_until_reached,
};
use crate::device::restart_reachability_properties::restarted_backup_checks::check_backup_catches_up_after;
use crate::support::hosting_properties::backup_group::{
    STEADY_TAKEOVER_SECONDS, start_backup_group,
};
use crate::support::hosting_properties::hosting_desk::heavy_cases;
use crate::support::property_failure::fail;
use crate::support::server_backups::read_app_servers;
use crate::support::test_device::TestDevice;

const NO_FRESH_COPY: &str = "the active server did not describe the copies";

fn read_fresh_app_servers(device: &TestDevice) -> Result<Value, String> {
    let app_servers = read_app_servers(device)?;
    let Some(servers) = app_servers["servers"].as_array() else {
        return Err(NO_FRESH_COPY.to_owned());
    };
    let has_a_fresh_copy =
        servers.iter().any(|server| server["copy"].is_object());
    if !has_a_fresh_copy {
        return Err(NO_FRESH_COPY.to_owned());
    }
    Ok(app_servers)
}

proptest! {
    #![proptest_config(heavy_cases(1))]

    #[test]
    fn test_peer_link_route_deliver_property_a_backup_follows_a_moved_active(
        write_count in 1_usize..3,
    ) {
        check_backup_catches_up_after(
            restart_with_the_port_taken,
            write_count,
        )?;
    }

    #[test]
    fn test_reuse_or_connect_property_a_paired_client_reaches_a_moved_active(
        _round in 0_u8..1,
    ) {
        let group =
            start_backup_group(STEADY_TAKEOVER_SECONDS).map_err(fail)?;
        let restarted =
            restart_the_active(group, restart_with_the_port_taken)
                .map_err(fail)?;
        restarted.wait_until_the_backup_caught_up().map_err(fail)?;

        let app_servers =
            retry_until_reached(|| read_fresh_app_servers(&restarted.backup));

        prop_assert!(app_servers.is_ok(), "{app_servers:?}");
    }
}
