use std::thread;

use orchestration_core::server_group::ServerStanding;
use proptest::prelude::*;

use crate::hosting_properties::backup_group::{
    STEADY_TAKEOVER_SECONDS, start_backup_group,
};
use crate::restart_reachability_properties::restart_support::{
    RestartedServer, WATCH_PERIOD, WATCHED_TAKEOVER_SECONDS,
    restart_the_active,
};
use crate::support::test_device::{TestDevice, fail};

pub fn check_backup_catches_up_after(
    restart: impl FnOnce(TestDevice) -> Result<RestartedServer, String>,
    write_count: usize,
) -> Result<(), TestCaseError> {
    let group = start_backup_group(STEADY_TAKEOVER_SECONDS).map_err(fail)?;

    let restarted = restart_the_active(group, restart).map_err(fail)?;

    for _ in 0..write_count {
        let name = restarted.write_a_project().map_err(fail)?;
        let copied =
            restarted.wait_until_the_backup_caught_up().map_err(fail)?;
        let copied_projects = copied["projects"].to_string();
        prop_assert!(copied_projects.contains(&name), "{copied_projects}");
    }
    Ok(())
}

pub fn check_restarted_active_keeps_its_writes(
    restart: impl FnOnce(TestDevice) -> Result<RestartedServer, String>,
    write_count: usize,
) -> Result<(), TestCaseError> {
    let group = start_backup_group(WATCHED_TAKEOVER_SECONDS).map_err(fail)?;
    let restarted = restart_the_active(group, restart).map_err(fail)?;
    let mut accepted_names = Vec::new();
    for _ in 0..write_count {
        accepted_names.push(restarted.write_a_project().map_err(fail)?);
    }

    thread::sleep(WATCH_PERIOD);
    let standing = restarted.read_active_standing().map_err(fail)?;
    let active_projects = restarted.read_active_projects().map_err(fail)?;
    let copied = restarted.wait_until_the_backup_caught_up().map_err(fail)?;

    prop_assert_eq!(standing, ServerStanding::Active);
    let copied_projects = copied["projects"].to_string();
    for name in &accepted_names {
        prop_assert!(active_projects.contains(name), "{active_projects}");
        prop_assert!(copied_projects.contains(name), "{copied_projects}");
    }
    Ok(())
}
