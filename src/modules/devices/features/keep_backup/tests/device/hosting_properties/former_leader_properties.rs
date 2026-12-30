use proptest::prelude::*;
use serde_json::json;

use crate::keep_backup::device::hosting_properties::old_backup_properties::{
    confirm_takeover, wait_for_question,
};
use crate::support::hosting_properties::backup_group::{
    BackupGroup, READY_TAKEOVER_SECONDS, TAKEOVER_LIMIT, revoke_device,
    start_backup_group,
};
use crate::support::hosting_properties::hosting_desk::heavy_cases;
use crate::support::property_failure::fail;
use crate::support::server_backups::{
    start_server_backup, wait_until_copied, wait_until_standing,
};
use crate::support::test_device::{TestDevice, read_device_id};

const OTHER_DEVICE_PREFIX: &str = "other-mac";

struct ReplacedLeader {
    former: TestDevice,
    successor: TestDevice,
}

fn pair_other_devices(
    group: &BackupGroup,
    count: usize,
) -> Result<Vec<TestDevice>, String> {
    let mut devices = Vec::new();
    for number in 0..count {
        let name = format!("{OTHER_DEVICE_PREFIX}-{number}");
        devices.push(group.pair_another_device(&name)?);
    }
    group.write_and_wait_for_copy()?;
    Ok(devices)
}

fn replace_with_an_old_copy(
    group: BackupGroup,
    change_the_leader: impl FnOnce(&TestDevice) -> Result<(), String>,
) -> Result<ReplacedLeader, String> {
    let BackupGroup {
        hosting, backup, ..
    } = group;
    let stopped_backup = backup.stop();
    change_the_leader(&hosting.device)?;
    let stopped_leader = hosting.device.stop();

    let successor = stopped_backup.start_again()?;
    wait_for_question(&successor)?;
    confirm_takeover(&successor)?;
    wait_until_standing(&successor, "active", TAKEOVER_LIMIT)?;
    Ok(ReplacedLeader {
        former: stopped_leader.start_again()?,
        successor,
    })
}

proptest! {
    #![proptest_config(heavy_cases(1))]

    #[test]
    fn test_follow_leader_property_a_missed_revocation_reaches_the_successor(
        revoked_count in 1_usize..3,
    ) {
        let group = start_backup_group(READY_TAKEOVER_SECONDS).map_err(fail)?;
        let revoked =
            pair_other_devices(&group, revoked_count).map_err(fail)?;
        let revoked_ids: Vec<String> = revoked
            .iter()
            .map(read_device_id)
            .collect::<Result<_, _>>()
            .map_err(fail)?;
        drop(revoked);

        let replaced = replace_with_an_old_copy(group, |leader| {
            revoked_ids.iter().try_for_each(|id| revoke_device(leader, id))
        })
        .map_err(fail)?;
        let copied = wait_until_copied(&replaced.successor, &replaced.former)
            .map_err(fail)?;

        for revoked_id in &revoked_ids {
            let is_revoked = &copied["devices"][revoked_id]["revoked"];
            prop_assert_eq!(is_revoked, &json!(true));
        }
    }

    #[test]
    fn test_follow_leader_property_a_missed_backup_locks_nobody_out(
        joined_count in 1_usize..3,
    ) {
        let group = start_backup_group(READY_TAKEOVER_SECONDS).map_err(fail)?;
        let joining = pair_other_devices(&group, joined_count).map_err(fail)?;

        let replaced = replace_with_an_old_copy(group, |_leader| {
            for device in joining {
                start_server_backup(&device)?;
            }
            Ok(())
        })
        .map_err(fail)?;
        let copied = wait_until_copied(&replaced.successor, &replaced.former);

        prop_assert!(copied.is_ok(), "{copied:?}");
    }
}
