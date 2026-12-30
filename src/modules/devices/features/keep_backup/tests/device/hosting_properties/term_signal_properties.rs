use std::thread;
use std::time::Duration;

use agon_modules::devices::{ServerStanding, ServerTerm, verify_server_term};
use proptest::prelude::*;

use crate::support::hosting_properties::backup_group::{
    STEADY_TAKEOVER_SECONDS, start_and_take_over, start_backup_group,
};
use crate::support::hosting_properties::hosting_desk::{
    heavy_cases, read_loopback_health, read_own_group,
};
use crate::support::hosting_properties::process_group::{
    move_backup_into_a_process, revoke_the_backup, wait_for_logged_line,
};
use crate::support::property_failure::fail;
use crate::support::revocation_and_repository_properties::refusal_steps::{
    MISDIRECTED_ANSWER_START, REMOVAL_LINE, read_state_in,
};
use crate::support::server_backups::{create_project, read_hosted_state};
use crate::support::test_device::TestDevice;

const QUIET_PERIOD: Duration = Duration::from_secs(8);
const LATE_PROJECT: &str = "after-the-revocation";

fn read_term(
    device: &TestDevice,
    port: u16,
) -> Result<ServerTerm, TestCaseError> {
    let view = read_own_group(device, port).map_err(fail)?;
    view.group.term.ok_or_else(|| fail("the group has no term"))
}

proptest! {
    #![proptest_config(heavy_cases(1))]

    #[test]
    fn test_remember_term_property_a_takeover_claims_the_next_term(
        _round in 0_u8..1,
    ) {
        let taken = start_and_take_over().map_err(fail)?;
        let identity = taken.backup.load_identity().map_err(fail)?;

        let term = read_term(&taken.backup, taken.backup_port)?;
        let view = read_own_group(&taken.backup, taken.backup_port)
            .map_err(fail)?;
        let device_id = identity.device_id();
        let own_member = view.group.find_member_of_device(&device_id);

        prop_assert_eq!(term.number, 2);
        prop_assert_eq!(&term.claimed_by, &identity.device_id());
        prop_assert_eq!(
            Some(&term.server_id),
            own_member.map(|member| &member.membership.server_id)
        );
        let device_key = identity.public_identity().signing_public_key;
        prop_assert!(verify_server_term(&term, &device_key).is_ok());
    }

    #[test]
    fn test_is_refusal_property_a_revoked_backup_stops_copying(
        _round in 0_u8..1,
    ) {
        let group =
            start_backup_group(STEADY_TAKEOVER_SECONDS).map_err(fail)?;
        let backup = move_backup_into_a_process(group, STEADY_TAKEOVER_SECONDS)
            .map_err(fail)?;

        revoke_the_backup(&backup).map_err(fail)?;
        wait_for_logged_line(&backup.host, REMOVAL_LINE).map_err(fail)?;
        let hosting_device = &backup.hosting.device;
        let late_id =
            create_project(hosting_device, &backup.workspace_id, LATE_PROJECT)
                .map_err(fail)?;
        thread::sleep(QUIET_PERIOD);
        let copied =
            read_state_in(backup.data_directory.path()).map_err(fail)?;
        let source = read_hosted_state(hosting_device).map_err(fail)?;

        prop_assert!(source["projects"].to_string().contains(&late_id));
        prop_assert!(!copied["projects"].to_string().contains(&late_id));
    }

    #[test]
    fn test_is_silence_property_a_steady_backup_outwaits_the_silence(
        _round in 0_u8..1,
    ) {
        let group =
            start_backup_group(STEADY_TAKEOVER_SECONDS).map_err(fail)?;

        let backup_port = group.backup_port;
        let backup = group.backup;
        drop(group.hosting);
        thread::sleep(QUIET_PERIOD);
        let health = read_loopback_health(backup_port).map_err(fail)?;
        let view = read_own_group(&backup, backup_port).map_err(fail)?;

        prop_assert!(health.starts_with(MISDIRECTED_ANSWER_START), "{health}");
        prop_assert_eq!(view.standing, ServerStanding::Backup);
    }
}
