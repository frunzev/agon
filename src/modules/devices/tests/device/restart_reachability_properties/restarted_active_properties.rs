use agon_modules::devices::ServerStanding;
use proptest::prelude::*;

use crate::device::restart_reachability_properties::restart_support::{
    restart_keeping_the_port_free, restart_the_active,
};
use crate::device::restart_reachability_properties::restarted_backup_checks::check_backup_catches_up_after;
use crate::support::hosting_properties::backup_group::{
    STEADY_TAKEOVER_SECONDS, start_backup_group,
};
use crate::support::hosting_properties::hosting_desk::{
    heavy_cases, read_group_over_peer_link,
};
use crate::support::property_failure::fail;
use crate::support::server_access::check_health_as;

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
    fn test_keep_group_property_clients_reach_a_restarted_active_as_before(
        _round in 0_u8..1,
    ) {
        let group =
            start_backup_group(STEADY_TAKEOVER_SECONDS).map_err(fail)?;
        let restarted =
            restart_the_active(group, restart_keeping_the_port_free)
                .map_err(fail)?;
        let old_address = &restarted.active.old_address;

        let answered = check_health_as(&restarted.backup, old_address);
        let view = read_group_over_peer_link(&restarted.backup, old_address)
            .map_err(fail)?;

        prop_assert_eq!(answered, Ok(()));
        prop_assert_eq!(view.standing, ServerStanding::Active);
    }
}
