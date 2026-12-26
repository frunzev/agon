use std::net::{Ipv4Addr, SocketAddr};
use std::thread;
use std::time::Duration;

use serde_json::json;

use crate::support::hosting_steps::{pick_free_port, read_health_answer};
use crate::support::paired_backups::{HostWithBackup, pair_backup_or_panic};
use crate::support::server_backups::{
    TAKEOVER_SECONDS, create_project, read_app_servers, read_hosted_state,
    start_server_backup, start_steady_backup_device, stop_server_backup,
    wait_until_copied,
};
use crate::support::test_device::{TestDevice, read_device_id};

const DETECTION_SLACK: Duration = Duration::from_secs(40);
const PROJECT_NAMES: [&str; 2] = ["copied-app", "copied-site"];
const REVOCATION_PAUSE: Duration = Duration::from_secs(3);
const MISDIRECTED_ANSWER_START: &str = "HTTP/1.1 421";

#[test]
fn test_start_server_backup_property_the_backup_keeps_a_verified_copy() {
    let HostWithBackup {
        hosting,
        backup,
        workspace_id,
    } = pair_backup_or_panic(start_steady_backup_device);

    let started = start_server_backup(&backup);
    for name in PROJECT_NAMES {
        let created = create_project(&hosting.device, &workspace_id, name);
        assert!(created.is_ok(), "{created:?}");
    }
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
    for name in PROJECT_NAMES {
        assert!(copied_text.contains(name), "{copied_text}");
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

#[test]
fn test_revoke_device_property_a_revoked_backup_never_takes_over() {
    let backup_port = pick_free_port().unwrap_or_default();
    let HostWithBackup {
        hosting, backup, ..
    } = pair_backup_or_panic(|| {
        TestDevice::start_keeping(backup_port, TAKEOVER_SECONDS)
    });
    let started = start_server_backup(&backup);
    assert!(started.is_ok(), "{started:?}");
    let backup_id = read_device_id(&backup).unwrap_or_default();

    let revoked = hosting.device.run(&json!({
        "command": "revoke_device",
        "device_id": backup_id,
    }));
    thread::sleep(REVOCATION_PAUSE);
    drop(hosting);
    thread::sleep(Duration::from_secs(TAKEOVER_SECONDS) + DETECTION_SLACK);
    let loopback = SocketAddr::from((Ipv4Addr::LOCALHOST, backup_port));
    let health = read_health_answer(loopback);

    assert!(revoked.is_ok(), "{revoked:?}");
    let Ok(health) = health else {
        panic!("the standby server still answers: {health:?}");
    };
    assert!(health.starts_with(MISDIRECTED_ANSWER_START), "{health}");
}
