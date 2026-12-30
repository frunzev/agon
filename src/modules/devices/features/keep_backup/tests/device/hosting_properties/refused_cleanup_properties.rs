use std::fs;
use std::io::ErrorKind;
use std::path::Path;
use std::process::Command;
use std::thread;

use proptest::prelude::*;
use serde_json::{Value, json};

use crate::support::error_description::describe;
use crate::support::hosting_properties::backup_group::{
    STEADY_TAKEOVER_SECONDS, pair_a_keeping_device, revoke_device,
};
use crate::support::hosting_properties::hosting_desk::{
    heavy_cases, read_own_group,
};
use crate::support::hosting_properties::logged_host::LoggedHost;
use crate::support::hosting_properties::process_group::{
    ProcessBackup, move_paired_device_into_a_process, wait_for_logged_line,
};
use crate::support::hosting_steps::HostingDevice;
use crate::support::property_failure::fail;
use crate::support::server_backups::SYNC_LIMIT;
use crate::support::waiting::wait_for;

const CLEANUP_LINE_START: &str =
    "the unfinished app server backup was not removed: ";
const HOSTED_SERVER_DIRECTORY: &str = "hosted-app-server";
const COPY_BEING_WRITTEN: &str = "state.tmp";
const FOLDER_IN_THE_WAY: &str = "state.json";
const PIPE_PROGRAM: &str = "mkfifo";
const JOINED_GROUP_SIZE: usize = 2;

fn create_pipe(path: &Path) -> Result<(), String> {
    let created = Command::new(PIPE_PROGRAM)
        .arg(path)
        .status()
        .map_err(describe)?;
    if !created.success() {
        return Err(format!("the pipe was not created: {created}"));
    }
    Ok(())
}

fn revoke_while_copying(
    hosting: &HostingDevice,
    device_id: &str,
    copy_pipe: &Path,
) -> Result<(), String> {
    wait_for(SYNC_LIMIT, "the backup to join", || {
        let view = read_own_group(&hosting.device, hosting.port)?;
        let has_joined = view.group.members.len() == JOINED_GROUP_SIZE;
        Ok(has_joined.then_some(()))
    })?;
    revoke_device(&hosting.device, device_id)?;
    let_the_copy_end(copy_pipe)
}

fn let_the_copy_end(copy_pipe: &Path) -> Result<(), String> {
    match fs::read(copy_pipe) {
        Err(problem) if problem.kind() != ErrorKind::NotFound => {
            Err(describe(problem))
        }
        _ => Ok(()),
    }
}

fn start_backup_on(host: &mut LoggedHost) -> Result<Value, String> {
    host.run(&json!({ "command": "start_server_backup" }))
}

proptest! {
    #![proptest_config(heavy_cases(1))]

    #[test]
    fn test_abandon_backup_property_a_refused_goodbye_is_logged(
        _round in 0_u8..1,
    ) {
        let paired =
            pair_a_keeping_device(STEADY_TAKEOVER_SECONDS).map_err(fail)?;
        let backup =
            move_paired_device_into_a_process(paired, STEADY_TAKEOVER_SECONDS)
                .map_err(fail)?;
        let ProcessBackup {
            hosting,
            mut host,
            data_directory,
            device_id,
            ..
        } = backup;
        let server_directory =
            data_directory.path().join(HOSTED_SERVER_DIRECTORY);
        fs::create_dir_all(server_directory.join(FOLDER_IN_THE_WAY))
            .map_err(fail)?;
        let copy_pipe = server_directory.join(COPY_BEING_WRITTEN);
        create_pipe(&copy_pipe).map_err(fail)?;

        let (started, revoked) = thread::scope(|scope| {
            let starting = scope.spawn(|| start_backup_on(&mut host));
            let revoked =
                revoke_while_copying(&hosting, &device_id, &copy_pipe);
            (starting.join(), revoked)
        });
        let started = started.map_err(|_| fail("the start panicked"))?;
        let logged =
            wait_for_logged_line(&host, CLEANUP_LINE_START).map_err(fail)?;

        prop_assert!(revoked.is_ok(), "{revoked:?}");
        prop_assert!(started.is_err(), "{started:?}");
        prop_assert!(logged.len() > CLEANUP_LINE_START.len());
        prop_assert!(!server_directory.exists());
    }
}
