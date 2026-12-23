use orchestration_core::server_group::ServerStanding;
use orchestration_node::server_address::ServerAddress;
use proptest::prelude::*;

use crate::hosting_properties::backup_group::{
    STEADY_TAKEOVER_SECONDS, start_backup_group,
};
use crate::hosting_properties::hosting_desk::{heavy_cases, read_group_at};
use crate::restart_reachability_properties::restart_support::{
    check_health_at, restart_keeping_the_port_free, restart_the_active,
};
use crate::restart_reachability_properties::restarted_backup_checks::{
    check_backup_catches_up_after, check_restarted_active_keeps_its_writes,
};
use crate::support::test_device::fail;

proptest! {
    #![proptest_config(heavy_cases(1))]

    #[test]
    fn test_keep_group_property_a_steady_backup_catches_up_after_a_restart(
        write_count in 1_usize..3,
    ) {
        check_backup_catches_up_after(
            restart_keeping_the_port_free,
            write_count,
        )?;
    }

    #[test]
    fn test_keep_group_property_a_ready_backup_keeps_restarted_writes(
        write_count in 1_usize..3,
    ) {
        check_restarted_active_keeps_its_writes(
            restart_keeping_the_port_free,
            write_count,
        )?;
    }

    #[test]
    fn test_keep_group_property_clients_reach_a_restarted_active_as_before(
        _round in 0_u8..1,
    ) {
        let group =
            start_backup_group(STEADY_TAKEOVER_SECONDS).map_err(fail)?;
        let restarted =
            restart_the_active(group, restart_keeping_the_port_free)
                .map_err(fail)?;
        let old_address = restarted.active.old_address.clone();

        let answered = check_health_at(&old_address);
        let view = read_group_at(
            &restarted.backup,
            &ServerAddress::Peer(old_address),
        )
        .map_err(fail)?;

        prop_assert_eq!(answered, Ok(()));
        prop_assert_eq!(view.standing, ServerStanding::Active);
    }
}
