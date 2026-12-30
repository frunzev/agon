use agon_modules::devices::ServerStanding;
use proptest::prelude::*;

use crate::device::restart_reachability_properties::restart_support::restart_with_the_port_taken;
use crate::support::hosting_properties::backup_group::{
    STEADY_TAKEOVER_SECONDS, shared_backup_group, start_backup_group,
};
use crate::support::hosting_properties::hosting_desk::{
    heavy_cases, read_own_group, shared_hosting,
    wait_until_listed_address_is_current, wait_until_server_standing,
};
use crate::support::property_failure::fail;
use crate::support::server_backups::{create_project, read_hosted_state};
use crate::support::test_device::TestDevice;

const ADDRESS_AUDIT_TEXT: &str = "Updated the address of";
const RESUMED_PROJECT: &str = "written-after-resuming";

#[derive(Debug)]
struct ResumedActive {
    active: TestDevice,
    backup: TestDevice,
    backup_port: u16,
    workspace_id: String,
}

fn resume_beside_a_backup() -> Result<ResumedActive, String> {
    let group = start_backup_group(STEADY_TAKEOVER_SECONDS)?;
    let port = group.hosting.port;
    let active = group.hosting.device.stop_and_start_again()?;
    wait_until_server_standing(&active, port, ServerStanding::Active)?;
    Ok(ResumedActive {
        active,
        backup: group.backup,
        backup_port: group.backup_port,
        workspace_id: group.workspace_id,
    })
}

fn count_audit_entries(
    device: &TestDevice,
    entry_text: &str,
) -> Result<usize, TestCaseError> {
    let state = read_hosted_state(device).map_err(fail)?;
    let audit_text = state["audit_log"].to_string();
    Ok(audit_text.matches(entry_text).count())
}

fn find_device_copy(
    viewer: &TestDevice,
    viewer_port: u16,
    copier: &TestDevice,
) -> Result<bool, TestCaseError> {
    let identity = copier.load_identity().map_err(fail)?;
    let view = read_own_group(viewer, viewer_port).map_err(fail)?;
    let device_id = identity.device_id();
    Ok(view.copies.iter().any(|copy| copy.device_id == device_id))
}

proptest! {
    #![proptest_config(heavy_cases(1))]

    #[test]
    fn test_decide_and_act_property_a_restarted_active_resumes(
        _round in 0_u8..1,
    ) {
        let resumed = resume_beside_a_backup().map_err(fail)?;

        let backup_view = read_own_group(&resumed.backup, resumed.backup_port)
            .map_err(fail)?;

        prop_assert_eq!(backup_view.standing, ServerStanding::Backup);
    }

    #[test]
    fn test_apply_action_property_a_resumed_active_accepts_writes(
        _round in 0_u8..1,
    ) {
        let resumed = resume_beside_a_backup().map_err(fail)?;

        let created = create_project(
            &resumed.active,
            &resumed.workspace_id,
            RESUMED_PROJECT,
        );

        prop_assert!(created.is_ok(), "{created:?}");
    }

    #[test]
    fn test_refresh_own_address_property_a_backup_restart_reaches_the_active(
        _round in 0_u8..1,
    ) {
        let group =
            start_backup_group(STEADY_TAKEOVER_SECONDS).map_err(fail)?;
        let moved_backup =
            restart_with_the_port_taken(group.backup).map_err(fail)?;

        wait_until_listed_address_is_current(
            &moved_backup.device,
            &group.hosting.device,
            group.hosting.port,
        )
        .map_err(fail)?;
        let updates =
            count_audit_entries(&group.hosting.device, ADDRESS_AUDIT_TEXT)?;

        prop_assert!(updates >= 1, "{updates}");
    }

    #[test]
    fn test_choose_leader_property_a_backup_copies_from_the_term_server(
        _round in 0_u8..1,
    ) {
        let group = shared_backup_group().map_err(fail)?;

        let has_copy = find_device_copy(
            &group.hosting.device,
            group.hosting.port,
            &group.backup,
        )?;

        prop_assert!(has_copy);
    }

    #[test]
    fn test_choose_leader_property_a_lone_active_has_no_followers(
        _round in 0_u8..1,
    ) {
        let hosting = shared_hosting().map_err(fail)?;

        let view =
            read_own_group(&hosting.device, hosting.port).map_err(fail)?;

        prop_assert!(view.copies.is_empty(), "{:?}", view.copies);
        prop_assert_eq!(view.standing, ServerStanding::Active);
    }
}
