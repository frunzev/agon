use proptest::prelude::*;

use crate::device::restart_reachability_properties::moved_servers::{
    ServerOnNewPort, host_a_server_on_a_new_port,
    host_an_announced_moved_server,
};
use crate::device::restart_reachability_properties::restart_support::{
    read_hosted_ipv4_port, restart_keeping_the_port_free, retry_until_reached,
    wait_for_the_new_announcement,
};
use crate::support::hosting_properties::hosting_desk::heavy_cases;
use crate::support::hosting_steps::start_hosting_device;
use crate::support::property_failure::fail;
use crate::support::server_access::check_health_as;

proptest! {
    #![proptest_config(heavy_cases(1))]

    #[test]
    fn test_find_moved_server_property_the_old_address_reaches_a_moved_one(
        _round in 0_u8..1,
    ) {
        let moved = host_an_announced_moved_server().map_err(fail)?;

        let answered = retry_until_reached(|| {
            check_health_as(&moved.device, &moved.old_address)
        });

        prop_assert_eq!(answered, Ok(()));
    }

    #[test]
    fn test_find_moved_peer_property_the_announcement_names_the_move(
        _round in 0_u8..1,
    ) {
        let ServerOnNewPort { moved, old_port, moved_port } =
            host_a_server_on_a_new_port().map_err(fail)?;

        let announced = wait_for_the_new_announcement(&moved).map_err(fail)?;

        prop_assert_eq!(announced.port, moved_port);
        prop_assert_ne!(announced.port, old_port);
    }

    #[test]
    fn test_find_moved_peer_property_a_plain_restart_announces_the_port(
        restart_count in 1_usize..3,
    ) {
        let hosting = start_hosting_device().map_err(fail)?;
        let mut device = hosting.device;
        let first_port = read_hosted_ipv4_port(&device).map_err(fail)?;

        for _ in 0..restart_count {
            let restarted =
                restart_keeping_the_port_free(device).map_err(fail)?;
            let announced =
                wait_for_the_new_announcement(&restarted).map_err(fail)?;
            prop_assert_eq!(announced.port, first_port);
            device = restarted.device;
        }
    }
}
