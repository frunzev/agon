use proptest::prelude::*;

use crate::device::restart_reachability_properties::restart_support::{
    RestartedServer, restart_the_active,
};
use crate::support::hosting_properties::backup_group::{
    STEADY_TAKEOVER_SECONDS, start_backup_group,
};
use crate::support::property_failure::fail;
use crate::support::test_device::TestDevice;

pub fn check_backup_catches_up_after(
    restart: impl FnOnce(TestDevice) -> Result<RestartedServer, String>,
    write_count: usize,
) -> Result<(), TestCaseError> {
    let group = start_backup_group(STEADY_TAKEOVER_SECONDS).map_err(fail)?;

    let restarted = restart_the_active(group, restart).map_err(fail)?;

    for _ in 0..write_count {
        let project_id = restarted.write_a_project().map_err(fail)?;
        let copied =
            restarted.wait_until_the_backup_caught_up().map_err(fail)?;
        let copied_projects = copied["projects"].to_string();
        prop_assert!(
            copied_projects.contains(&project_id),
            "{copied_projects}"
        );
    }
    Ok(())
}
