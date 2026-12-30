use proptest::prelude::*;

use crate::device::restart_reachability_properties::moved_servers::{
    ServerOnNewPort, host_a_server_on_a_new_port,
};
use crate::device::restart_reachability_properties::restart_support::{
    read_hosted_ipv4_port, restart_keeping_the_port_free,
    restart_with_the_port_taken,
};
use crate::support::hosting_properties::backup_group::{
    STEADY_TAKEOVER_SECONDS, start_backup_group,
};
use crate::support::hosting_properties::hosting_desk::{
    heavy_cases, read_hosted_peer_address, read_loopback_health,
};
use crate::support::hosting_steps::{
    HEALTHY_ANSWER_START, HostingDevice, start_hosting_device,
};
use crate::support::property_failure::fail;
use crate::support::server_access::check_health_as;

proptest! {
    #![proptest_config(heavy_cases(1))]

    #[test]
    fn test_reopen_front_door_property_restarts_keep_the_ipv4_port(
        restart_count in 1_usize..3,
    ) {
        let hosting = start_hosting_device().map_err(fail)?;
        let HostingDevice { mut device, .. } = hosting;
        let first_port = read_hosted_ipv4_port(&device).map_err(fail)?;

        for _ in 0..restart_count {
            device = device.stop_and_start_again().map_err(fail)?;
            let again_port = read_hosted_ipv4_port(&device).map_err(fail)?;
            prop_assert_eq!(again_port, first_port);
        }
    }

    #[test]
    fn test_reopen_front_door_property_a_moved_port_is_kept_next_time(
        restart_count in 1_usize..3,
    ) {
        let ServerOnNewPort { moved, old_port, moved_port } =
            host_a_server_on_a_new_port().map_err(fail)?;
        drop(moved.taken_port);

        prop_assert_ne!(moved_port, old_port);
        let mut device = moved.device;
        for _ in 0..restart_count {
            device = device.stop_and_start_again().map_err(fail)?;
            let again_port = read_hosted_ipv4_port(&device).map_err(fail)?;
            prop_assert_eq!(again_port, moved_port);
        }
    }

    #[test]
    fn test_hosted_endpoint_open_property_a_moved_server_still_serves(
        _round in 0_u8..1,
    ) {
        let hosting = start_hosting_device().map_err(fail)?;
        let port = hosting.port;

        let moved =
            restart_with_the_port_taken(hosting.device).map_err(fail)?;
        let health = read_loopback_health(port).map_err(fail)?;
        let new_address =
            read_hosted_peer_address(&moved.device).map_err(fail)?;
        let answered = check_health_as(&moved.device, &new_address);

        prop_assert!(health.starts_with(HEALTHY_ANSWER_START), "{health}");
        prop_assert_eq!(answered, Ok(()));
        prop_assert_eq!(
            new_address.endpoint_public_key,
            moved.old_address.endpoint_public_key
        );
    }

    #[test]
    fn test_hosted_endpoint_open_property_the_old_address_answers_a_restart(
        restart_count in 1_usize..3,
    ) {
        let hosting = start_hosting_device().map_err(fail)?;
        let HostingDevice { mut device, .. } = hosting;
        let first_address =
            read_hosted_peer_address(&device).map_err(fail)?;

        for _ in 0..restart_count {
            let restarted =
                restart_keeping_the_port_free(device).map_err(fail)?;
            let answered =
                check_health_as(&restarted.device, &first_address);
            prop_assert_eq!(answered, Ok(()));
            device = restarted.device;
        }
    }

    #[test]
    fn test_hosted_endpoint_open_property_a_backup_keeps_its_port(
        _round in 0_u8..1,
    ) {
        let group =
            start_backup_group(STEADY_TAKEOVER_SECONDS).map_err(fail)?;
        let first_port = read_hosted_ipv4_port(&group.backup).map_err(fail)?;

        let group = group.restart_the_backup().map_err(fail)?;
        let again_port = read_hosted_ipv4_port(&group.backup).map_err(fail)?;

        prop_assert_eq!(again_port, first_port);
    }
}
