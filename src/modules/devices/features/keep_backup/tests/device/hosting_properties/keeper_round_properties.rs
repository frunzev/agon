use std::thread;
use std::time::Duration;

use agon_modules::devices::ServerStanding;
use proptest::prelude::*;

use crate::support::hosting_properties::backup_group::{
    STEADY_TAKEOVER_SECONDS, shared_backup_group, start_backup_group,
};
use crate::support::hosting_properties::hosting_desk::{
    heavy_cases, read_own_group, shared_hosting,
};
use crate::support::property_failure::fail;
use crate::support::server_backups::read_hosted_state;
use crate::support::test_device::TestDevice;
use crate::support::waiting::wait_for;

const CHECK_PAUSE: Duration = Duration::from_secs(6);
const MATCH_LIMIT: Duration = Duration::from_secs(30);

fn wait_until_view_matches_saved(
    device: &TestDevice,
    port: u16,
) -> Result<(), String> {
    wait_for(MATCH_LIMIT, "the view to match the saved group", || {
        let view = read_own_group(device, port)?;
        let saved = read_hosted_state(device)?;
        let viewed = serde_json::to_value(&view.group)
            .map_err(|problem| problem.to_string())?;
        Ok((viewed == saved["server_group"]).then_some(()))
    })
}

proptest! {
    #![proptest_config(heavy_cases(1))]

    #[test]
    fn test_keep_group_property_keeps_following_across_writes(
        write_count in 1_usize..4,
    ) {
        let group = shared_backup_group().map_err(fail)?;

        for _ in 0..write_count {
            let copied = group.write_and_wait_for_copy();
            prop_assert!(copied.is_ok(), "{copied:?}");
        }
    }

    #[test]
    fn test_keep_group_property_the_copy_equals_its_source(
        project_count in 1_usize..3,
    ) {
        let group =
            start_backup_group(STEADY_TAKEOVER_SECONDS).map_err(fail)?;

        for _ in 0..project_count {
            group.write_and_wait_for_copy().map_err(fail)?;
        }
        let equal = wait_for(MATCH_LIMIT, "the copy to equal its source", || {
            let source = read_hosted_state(&group.hosting.device)?;
            let copied = read_hosted_state(&group.backup)?;
            Ok((copied == source).then_some(()))
        });

        prop_assert!(equal.is_ok(), "{equal:?}");
    }

    #[test]
    fn test_run_round_property_a_lone_active_stays_active(
        check_count in 2_usize..4,
    ) {
        let hosting = shared_hosting().map_err(fail)?;
        let first =
            read_own_group(&hosting.device, hosting.port).map_err(fail)?;

        for _ in 0..check_count {
            thread::sleep(CHECK_PAUSE);
            let view =
                read_own_group(&hosting.device, hosting.port).map_err(fail)?;
            prop_assert_eq!(view.standing, ServerStanding::Active);
            prop_assert_eq!(&view.group.term, &first.group.term);
        }
    }

    #[test]
    fn test_follow_leader_property_copied_projects_stay_copied(
        write_count in 1_usize..3,
    ) {
        let group = shared_backup_group().map_err(fail)?;
        let mut copied_counts: Vec<usize> = Vec::new();

        for _ in 0..write_count {
            let copied = group.write_and_wait_for_copy().map_err(fail)?;
            let projects = copied["projects"].as_object();
            let project_count = projects.map(serde_json::Map::len);
            copied_counts.push(project_count.unwrap_or_default());
        }

        for pair in copied_counts.windows(2) {
            prop_assert!(pair[0] < pair[1], "{copied_counts:?}");
        }
    }

    #[test]
    fn test_describe_group_property_matches_the_saved_group(
        _round in 0_u8..1,
    ) {
        let hosting = shared_hosting().map_err(fail)?;

        let matched =
            wait_until_view_matches_saved(&hosting.device, hosting.port);

        prop_assert!(matched.is_ok(), "{matched:?}");
    }

    #[test]
    fn test_describe_group_property_the_backup_view_matches_its_copy(
        _round in 0_u8..1,
    ) {
        let group = shared_backup_group().map_err(fail)?;

        let matched =
            wait_until_view_matches_saved(&group.backup, group.backup_port);

        prop_assert!(matched.is_ok(), "{matched:?}");
    }
}
