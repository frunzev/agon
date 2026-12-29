use serde_json::json;

use crate::support::paired_backups::{HostWithBackup, pair_backup_or_panic};
use crate::support::server_backups::{
    create_project, read_app_servers, read_hosted_state, start_server_backup,
    start_steady_backup_device, stop_server_backup, wait_until_copied,
};

const PROJECT_NAMES: [&str; 2] = ["copied-app", "copied-site"];

#[test]
fn test_start_server_backup_property_the_backup_keeps_a_verified_copy() {
    let HostWithBackup {
        hosting,
        backup,
        workspace_id,
    } = pair_backup_or_panic(start_steady_backup_device);

    let started = start_server_backup(&backup);
    let project_ids = PROJECT_NAMES.map(|name| {
        let created = create_project(&hosting.device, &workspace_id, name);
        created.unwrap_or_else(|problem| panic!("{problem}"))
    });
    let copied = wait_until_copied(&hosting.device, &backup);
    let hosting_view = read_app_servers(&hosting.device);
    let active_stops = stop_server_backup(&hosting.device);
    let second_start = start_server_backup(&hosting.device);

    let Ok(started) = started else {
        panic!("the backup starts: {started:?}");
    };
    assert_eq!(started["this_device"], "backup");
    assert_eq!(started["servers"][0]["standing"], "active");
    assert_eq!(started["servers"][1]["standing"], "backup");
    assert_eq!(started["can_keep_backup"], true);
    let Ok(copied) = copied else {
        panic!("the backup catches up: {copied:?}");
    };
    let copied_text = copied["projects"].to_string();
    for project_id in &project_ids {
        assert!(copied_text.contains(project_id), "{copied_text}");
    }
    let Ok(hosting_view) = hosting_view else {
        panic!("the hosting device shows the servers");
    };
    assert_eq!(hosting_view["this_device"], "active");
    assert_eq!(hosting_view["servers"][0]["copy"], json!(null));
    let backup_copy = &hosting_view["servers"][1]["copy"];
    assert!(backup_copy["changes_behind"].is_u64(), "{hosting_view}");
    assert!(backup_copy["verified_at"].is_string(), "{hosting_view}");
    assert_eq!(
        active_stops,
        Err("this device is the active app server".to_owned())
    );
    assert_eq!(
        second_start,
        Err("this device already keeps the app server".to_owned())
    );
}

#[test]
fn test_stop_server_backup_property_the_device_leaves_the_group() {
    let HostWithBackup {
        hosting, backup, ..
    } = pair_backup_or_panic(start_steady_backup_device);
    let started = start_server_backup(&backup);
    assert!(started.is_ok(), "{started:?}");

    let stopped = stop_server_backup(&backup);
    let stopped_again = stop_server_backup(&backup);
    let hosting_view = read_app_servers(&hosting.device);
    let state_left = read_hosted_state(&backup);

    let Ok(stopped) = stopped else {
        panic!("the backup stops: {stopped:?}");
    };
    assert_eq!(stopped["this_device"], "none");
    assert_eq!(stopped["servers"].as_array().map(Vec::len), Some(1));
    assert_eq!(
        stopped_again,
        Err("this device keeps no app server".to_owned())
    );
    let Ok(hosting_view) = hosting_view else {
        panic!("the hosting device shows the servers");
    };
    assert_eq!(hosting_view["servers"].as_array().map(Vec::len), Some(1));
    assert!(state_left.is_err(), "{state_left:?}");
}
