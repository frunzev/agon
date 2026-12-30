use std::fs;

use proptest::prelude::*;
use serde_json::json;

use super::backup_fixtures::{list_server_device_ids, pair_backup_device};
use crate::support::json_text::read_text;
use crate::support::property_failure::fail;
use crate::support::runtime_commands::run_on_runtime;
use crate::support::server_access::check_health_at;
use crate::support::server_backups::start_server_backup;
use crate::support::server_hosting_backup_properties::hosted_files::{
    is_port_free, loopback_address,
};
use crate::support::server_hosting_backup_properties::hosting_folder::HostingFolder;
use crate::support::server_hosting_backup_properties::runtime_steps::{
    host_on, hosted_directory_in, hosted_record_in,
};

const STOP_CASES: u32 = 2;
const STATE_FILE_NAME: &str = "state.json";

fn project_name_strategy() -> impl Strategy<Value = String> {
    "kept-[a-z]{3,10}"
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(STOP_CASES))]

    #[test]
    fn test_stop_hosted_app_server_property_a_stopped_node_frees_the_port(
        cycle_count in 1_usize..3,
    ) {
        let folder = HostingFolder::create()?;
        folder.host_and_stop()?;
        let port = folder.port;

        for _ in 0..cycle_count {
            prop_assert!(is_port_free(port));
            let health = check_health_at(&loopback_address(port));
            prop_assert!(health.is_err(), "{:?}", health);
            let runtime = folder.start()?;
            prop_assert!(!is_port_free(port));
            drop(runtime);
        }
        prop_assert!(is_port_free(port));
    }

    #[test]
    fn test_stop_hosted_app_server_property_stopping_keeps_the_state(
        project_name in project_name_strategy(),
    ) {
        let folder = HostingFolder::create()?;
        let runtime = folder.start()?;
        let account = host_on(&runtime).map_err(fail)?;
        let workspace_id =
            read_text(&account, "/workspaces/0/id").map_err(fail)?;
        let created = run_on_runtime(&runtime, &json!({
            "command": "create_project",
            "workspace_id": workspace_id,
            "name": project_name,
            "repositories": [],
        }));
        let project_id =
            read_text(&created.map_err(fail)?, "/id").map_err(fail)?;

        drop(runtime);
        let data_path = folder.data_directory.path();
        let server_directory = hosted_directory_in(data_path);
        let state_path = server_directory.join(STATE_FILE_NAME);
        let state_text = fs::read_to_string(&state_path).map_err(fail)?;
        let restarted = folder.start()?;
        let projects = run_on_runtime(&restarted, &json!({
            "command": "list_projects",
            "workspace_id": workspace_id,
        }));

        prop_assert!(hosted_record_in(data_path).exists());
        prop_assert!(state_text.contains(&project_id));
        let projects_text = projects.map_err(fail)?.to_string();
        prop_assert!(projects_text.contains(&project_name));
    }
}

#[test]
fn test_stop_hosted_app_server_property_a_stopped_backup_stays_a_member() {
    let Ok(group) = pair_backup_device() else {
        panic!("the backup device pairs with the hosting device");
    };
    let started = start_server_backup(&group.backup);
    assert!(started.is_ok(), "{started:?}");
    let listed_before = list_server_device_ids(&group.hosting.device);

    let stopped = group.backup.stop();
    let listed_after = list_server_device_ids(&group.hosting.device);
    let port_was_freed = is_port_free(group.backup_port);
    drop(stopped);

    assert_eq!(listed_before.as_ref().map(Vec::len), Ok(2));
    assert_eq!(listed_after, listed_before);
    assert!(port_was_freed);
}
