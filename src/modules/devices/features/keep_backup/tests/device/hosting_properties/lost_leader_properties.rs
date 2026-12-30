use std::fs::{self, OpenOptions};
use std::path::PathBuf;
use std::process::Command;
use std::thread;
use std::time::Duration;

use proptest::prelude::*;
use serde_json::Value;
use uuid::Uuid;

use crate::support::error_description::describe;
use crate::support::hosting_properties::backup_group::{
    READY_TAKEOVER_SECONDS, STEADY_TAKEOVER_SECONDS, start_backup_group,
};
use crate::support::hosting_properties::hosting_desk::heavy_cases;
use crate::support::hosting_steps::HOSTED_SERVER_DIRECTORY;
use crate::support::property_failure::fail;
use crate::support::server_backups::{
    SYNC_LIMIT, read_app_servers, read_hosted_state, start_server_backup,
    wait_until_copied,
};
use crate::support::test_device::TestDevice;
use crate::support::waiting::wait_for;

const STOP_MOMENT_CASES: u32 = 2;
const LATEST_STOP_MILLISECONDS: u64 = 4000;
const SENT_FILES_DIRECTORY: &str = "attached-files";
const PIPE_PROGRAM: &str = "mkfifo";
const SECOND_BACKUP_NAME: &str = "mini";
const BOTH_TOOK_OVER: &str = "both backups took over";

struct EndlessFile {
    path: PathBuf,
}

impl EndlessFile {
    fn place_on(device: &TestDevice) -> Result<Self, String> {
        let workspace_directory = device
            .data_directory
            .path()
            .join(HOSTED_SERVER_DIRECTORY)
            .join(SENT_FILES_DIRECTORY)
            .join(Uuid::new_v4().to_string());
        fs::create_dir_all(&workspace_directory).map_err(describe)?;
        let path = workspace_directory.join(Uuid::new_v4().to_string());
        let created = Command::new(PIPE_PROGRAM)
            .arg(&path)
            .status()
            .map_err(describe)?;
        if !created.success() {
            return Err(format!("the pipe was not created: {created}"));
        }
        Ok(Self { path })
    }

    fn end(self) -> Result<(), String> {
        let _writer = OpenOptions::new()
            .read(true)
            .write(true)
            .open(&self.path)
            .map_err(describe)?;
        fs::remove_file(&self.path).map_err(describe)
    }
}

fn read_followed_term(device: &TestDevice) -> Result<Value, String> {
    Ok(read_hosted_state(device)?["server_group"]["term"].take())
}

fn wait_until_followed(
    leader: &TestDevice,
    follower: &TestDevice,
) -> Result<(), String> {
    wait_for(SYNC_LIMIT, "the second backup to follow the first", || {
        if read_app_servers(follower)?["this_device"] == "active" {
            return Err(BOTH_TOOK_OVER.to_owned());
        }
        let leader_term = read_followed_term(leader)?;
        let followed_term = read_followed_term(follower)?;
        Ok((followed_term == leader_term).then_some(()))
    })
}

fn any_early_moment() -> impl Strategy<Value = Duration> {
    let milliseconds =
        prop_oneof![3 => Just(0), 1 => 0..LATEST_STOP_MILLISECONDS];
    milliseconds.prop_map(Duration::from_millis)
}

proptest! {
    #![proptest_config(heavy_cases(STOP_MOMENT_CASES))]

    #[test]
    fn test_keep_group_property_a_leader_lost_early_is_replaced(
        stop_moment in any_early_moment(),
    ) {
        let group = start_backup_group(READY_TAKEOVER_SECONDS).map_err(fail)?;

        thread::sleep(stop_moment);
        let taken_over = group.stop_active_and_wait_for_takeover();

        prop_assert!(taken_over.is_ok(), "{taken_over:?}");
    }

    #[test]
    fn test_keep_group_property_only_the_first_backup_takes_over(
        stop_moment in any_early_moment(),
    ) {
        let group = start_backup_group(READY_TAKEOVER_SECONDS).map_err(fail)?;
        let second =
            group.pair_another_device(SECOND_BACKUP_NAME).map_err(fail)?;
        start_server_backup(&second).map_err(fail)?;
        wait_until_copied(&group.hosting.device, &group.backup)
            .map_err(fail)?;

        thread::sleep(stop_moment);
        let taken_over =
            group.stop_active_and_wait_for_takeover().map_err(fail)?;
        let followed = wait_until_followed(&taken_over.backup, &second);

        prop_assert!(followed.is_ok(), "{followed:?}");
    }
}

proptest! {
    #![proptest_config(heavy_cases(1))]

    #[test]
    fn test_keep_group_property_an_endless_file_holds_up_no_round(
        write_count in 2_usize..4,
    ) {
        let group =
            start_backup_group(STEADY_TAKEOVER_SECONDS).map_err(fail)?;
        let endless_file =
            EndlessFile::place_on(&group.hosting.device).map_err(fail)?;

        let copying: Result<Vec<Value>, String> = (0..write_count)
            .map(|_| group.write_and_wait_for_copy())
            .collect();
        endless_file.end().map_err(fail)?;

        prop_assert!(copying.is_ok(), "{copying:?}");
    }
}
