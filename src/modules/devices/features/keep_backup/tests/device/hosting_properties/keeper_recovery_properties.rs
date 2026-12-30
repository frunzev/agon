use std::fs;
use std::path::Path;

use agon_modules::devices::ServerStanding;
use proptest::prelude::*;

use crate::device::local_network_properties::counting_peer_server::CountingPeerServer;
use crate::support::error_description::describe;
use crate::support::hosting_properties::backup_group::{
    BackupGroup, READY_TAKEOVER_SECONDS, STEADY_TAKEOVER_SECONDS,
    start_backup_group,
};
use crate::support::hosting_properties::hosting_desk::{
    heavy_cases, hosting_configuration, keeping_configuration,
    read_group_with, stop_and_keep_data, wait_for_standing_seen_by,
    wait_until_server_standing,
};
use crate::support::hosting_properties::logged_host::LoggedHost;
use crate::support::hosting_properties::process_group::{
    ProcessBackup, move_backup_into_a_process, wait_for_logged_line,
};
use crate::support::hosting_steps::{HOSTED_SERVER_DIRECTORY, HostingDevice};
use crate::support::json_text::read_text;
use crate::support::property_failure::fail;
use crate::support::saved_peer_secret::load_saved_peer_secret;
use crate::support::server_backups::{
    SYNC_LIMIT, build_project_command, create_project,
};
use crate::support::waiting::wait_for;

const KEEPER_LINE_START: &str = "the app server group keeper hit a problem: ";
const REFUSAL_TEXT: &str = "Not Found";
const IDENTITY_FILE_NAME: &str = "device-identity.key";
const STATE_FILE_NAME: &str = "state.json";
const LATE_PROJECT: &str = "written-after-the-refusals";
const LAST_COPIED_PROJECT: &str = "written-before-the-freeze";

fn wait_until_copy_holds(
    server_directory: &Path,
    project_id: &str,
) -> Result<(), String> {
    let state_path = server_directory.join(STATE_FILE_NAME);
    wait_for(SYNC_LIMIT, "the copy to hold the project", || {
        let state = fs::read_to_string(&state_path).map_err(describe)?;
        Ok(state.contains(project_id).then_some(()))
    })
}

proptest! {
    #![proptest_config(heavy_cases(1))]

    #[test]
    fn test_keep_group_property_a_refusing_leader_is_logged_and_outlived(
        _round in 0_u8..1,
    ) {
        let group =
            start_backup_group(STEADY_TAKEOVER_SECONDS).map_err(fail)?;
        let backup =
            move_backup_into_a_process(group, STEADY_TAKEOVER_SECONDS)
                .map_err(fail)?;
        let ProcessBackup {
            hosting,
            host,
            data_directory,
            workspace_id,
            ..
        } = backup;
        let leader_directory =
            hosting.device.data_directory.path().to_owned();
        let backup_secret_path =
            data_directory.path().join(IDENTITY_FILE_NAME);
        let backup_secret =
            load_saved_peer_secret(&backup_secret_path).map_err(fail)?;
        let copy_directory =
            data_directory.path().join(HOSTED_SERVER_DIRECTORY);
        let port = hosting.port;
        let stopped = hosting.device.stop();

        let impostor =
            CountingPeerServer::impersonate(&leader_directory).map_err(fail)?;
        impostor.know_caller(&backup_secret).map_err(fail)?;
        let logged = wait_for_logged_line(&host, KEEPER_LINE_START)
            .map_err(fail)?;
        drop(impostor);
        let leader = stopped.start_again().map_err(fail)?;
        wait_until_server_standing(&leader, port, ServerStanding::Active)
            .map_err(fail)?;
        let late_id = create_project(&leader, &workspace_id, LATE_PROJECT)
            .map_err(fail)?;
        let copied = wait_until_copy_holds(&copy_directory, &late_id);

        prop_assert!(logged.contains(REFUSAL_TEXT), "{logged}");
        prop_assert!(copied.is_ok(), "{copied:?}");
    }

    #[test]
    fn test_apply_action_property_a_thawed_active_yields_to_its_successor(
        _round in 0_u8..1,
    ) {
        let group =
            start_backup_group(STEADY_TAKEOVER_SECONDS).map_err(fail)?;
        let BackupGroup {
            hosting,
            backup,
            backup_port,
            workspace_id,
            ..
        } = group;
        let HostingDevice { device, port, .. } = hosting;
        let active_identity = device.load_identity().map_err(fail)?;
        let backup_identity = backup.load_identity().map_err(fail)?;

        let active_data = stop_and_keep_data(device);
        let active_configuration =
            hosting_configuration(active_data.path(), port);
        let mut active =
            LoggedHost::start(&active_configuration).map_err(fail)?;
        wait_for_standing_seen_by(
            &active_identity,
            port,
            ServerStanding::Active,
        )
        .map_err(fail)?;
        let backup_data = stop_and_keep_data(backup);
        let backup_configuration = keeping_configuration(
            backup_data.path(),
            backup_port,
            READY_TAKEOVER_SECONDS,
        );
        let successor =
            LoggedHost::start(&backup_configuration).map_err(fail)?;
        let last_change =
            build_project_command(&workspace_id, LAST_COPIED_PROJECT);
        let created = active.run(&last_change).map_err(fail)?;
        let last_id = read_text(&created, "/id").map_err(fail)?;
        let copy_directory = backup_data.path().join(HOSTED_SERVER_DIRECTORY);
        wait_until_copy_holds(&copy_directory, &last_id)
            .map_err(fail)?;

        active.freeze().map_err(fail)?;
        let taken_over = wait_for_standing_seen_by(
            &backup_identity,
            backup_port,
            ServerStanding::Active,
        );
        active.thaw().map_err(fail)?;
        let taken_over = taken_over.map_err(fail)?;
        let new_term = &taken_over.group.term;
        let yielded = wait_for(SYNC_LIMIT, "the new leader's term", || {
            let view = read_group_with(&active_identity, port)?;
            Ok((view.group.term == *new_term).then_some(view))
        })
        .map_err(fail)?;
        successor.stop().map_err(fail)?;
        active.stop().map_err(fail)?;

        prop_assert_eq!(yielded.standing, ServerStanding::Backup);
    }
}
