use std::thread;
use std::time::Duration;

use chrono::{DateTime, Utc};
use proptest::prelude::*;
use serde_json::{Value, json};

use crate::support::error_description::describe;
use crate::support::hosting_properties::backup_group::{
    BackupGroup, READY_TAKEOVER_SECONDS, STEADY_TAKEOVER_SECONDS,
    TAKEOVER_LIMIT, start_backup_group,
};
use crate::support::hosting_properties::hosting_desk::heavy_cases;
use crate::support::hosting_steps::read_status;
use crate::support::property_failure::fail;
use crate::support::server_backups::{read_hosted_state, wait_until_standing};
use crate::support::test_device::{StoppedDevice, TestDevice};
use crate::support::waiting::wait_for;

const QUESTION_LIMIT: Duration = Duration::from_secs(60);
const QUIET_PERIOD: Duration = Duration::from_secs(12);
const NOTHING_ASKED: &str = "no old copy is waiting for an answer";

struct UnreachedBackup {
    stopped_host: StoppedDevice,
    backup: TestDevice,
    copied_state: Value,
    stopped_at: DateTime<Utc>,
}

fn start_unreached_backup(
    write_count: usize,
) -> Result<UnreachedBackup, String> {
    let group = start_backup_group(READY_TAKEOVER_SECONDS)?;
    for _ in 0..write_count {
        group.write_and_wait_for_copy()?;
    }
    let BackupGroup {
        hosting, backup, ..
    } = group;
    let copied_state = read_hosted_state(&backup)?;
    let stopped_backup = backup.stop();
    let stopped_at = Utc::now();
    let stopped_host = hosting.device.stop();
    Ok(UnreachedBackup {
        stopped_host,
        backup: stopped_backup.start_again()?,
        copied_state,
        stopped_at,
    })
}

fn read_question(
    device: &TestDevice,
) -> Result<Option<DateTime<Utc>>, String> {
    let server_health = json!({ "command": "retry_server" });
    let copy_saved_at =
        device.run(&server_health)?["old_copy_saved_at"].take();
    serde_json::from_value(copy_saved_at).map_err(describe)
}

pub fn wait_for_question(
    device: &TestDevice,
) -> Result<DateTime<Utc>, String> {
    wait_for(QUESTION_LIMIT, "the backup to ask", || {
        read_question(device)
    })
}

pub fn confirm_takeover(device: &TestDevice) -> Result<Value, String> {
    device.run(&json!({ "command": "take_over_app_server" }))
}

pub fn read_standing(device: &TestDevice) -> Result<Value, String> {
    Ok(read_status(device)?["app_servers"]["this_device"].take())
}

proptest! {
    #![proptest_config(heavy_cases(1))]

    #[test]
    fn test_ask_before_takeover_property_an_unreached_backup_only_asks(
        write_count in 1_usize..3,
    ) {
        let unreached = start_unreached_backup(write_count).map_err(fail)?;
        let backup = &unreached.backup;

        let copy_saved_at = wait_for_question(backup).map_err(fail)?;
        thread::sleep(QUIET_PERIOD);

        let standing = read_standing(backup).map_err(fail)?;
        prop_assert_eq!(standing, json!("backup"));
        prop_assert!(copy_saved_at <= unreached.stopped_at);
        let kept_state = read_hosted_state(backup).map_err(fail)?;
        prop_assert_eq!(kept_state, unreached.copied_state);
    }

    #[test]
    fn test_ask_before_takeover_property_a_confirmed_copy_takes_over(
        write_count in 1_usize..3,
    ) {
        let unreached = start_unreached_backup(write_count).map_err(fail)?;
        let backup = &unreached.backup;
        wait_for_question(backup).map_err(fail)?;

        confirm_takeover(backup).map_err(fail)?;
        wait_until_standing(backup, "active", TAKEOVER_LIMIT)
            .map_err(fail)?;

        prop_assert_eq!(read_question(backup).map_err(fail)?, None);
        let kept_state = read_hosted_state(backup).map_err(fail)?;
        let copied_state = &unreached.copied_state;
        prop_assert_eq!(&kept_state["projects"], &copied_state["projects"]);
    }

    #[test]
    fn test_ask_before_takeover_property_a_returning_server_ends_it(
        write_count in 1_usize..3,
    ) {
        let unreached = start_unreached_backup(write_count).map_err(fail)?;
        let backup = &unreached.backup;
        wait_for_question(backup).map_err(fail)?;

        let host = unreached.stopped_host.start_again().map_err(fail)?;
        wait_for(QUESTION_LIMIT, "the question to end", || {
            Ok(read_question(backup)?.is_none().then_some(()))
        })
        .map_err(fail)?;

        let refused = confirm_takeover(backup).err().unwrap_or_default();
        prop_assert!(refused.contains(NOTHING_ASKED), "{}", refused);
        let backup_standing = read_standing(backup).map_err(fail)?;
        let host_standing = read_standing(&host).map_err(fail)?;
        prop_assert_eq!(backup_standing, json!("backup"));
        prop_assert_eq!(host_standing, json!("active"));
    }

    #[test]
    fn test_ask_before_takeover_property_nothing_asked_takes_nothing_over(
        attempt_count in 1_usize..3,
    ) {
        let group =
            start_backup_group(STEADY_TAKEOVER_SECONDS).map_err(fail)?;

        for device in [&group.backup, &group.hosting.device] {
            for _ in 0..attempt_count {
                let refused = confirm_takeover(device);
                let problem = refused.err().unwrap_or_default();
                prop_assert!(problem.contains(NOTHING_ASKED), "{}", problem);
            }
        }

        let backup_standing = read_standing(&group.backup).map_err(fail)?;
        prop_assert_eq!(backup_standing, json!("backup"));
    }
}
