use std::net::{Ipv4Addr, SocketAddr};
use std::thread;
use std::time::Duration;

use serde_json::json;

use crate::support::free_port::pick_free_port;
use crate::support::hosting_steps::read_health_answer;
use crate::support::paired_backups::{HostWithBackup, pair_backup_or_panic};
use crate::support::server_backups::{TAKEOVER_SECONDS, start_server_backup};
use crate::support::test_device::{TestDevice, read_device_id};

const DETECTION_SLACK: Duration = Duration::from_secs(40);
const REVOCATION_PAUSE: Duration = Duration::from_secs(3);
const MISDIRECTED_ANSWER_START: &str = "HTTP/1.1 421";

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
