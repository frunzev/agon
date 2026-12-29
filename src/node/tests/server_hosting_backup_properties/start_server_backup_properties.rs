use proptest::prelude::*;
use proptest::sample::select;
use serde_json::Value;

use crate::server_hosting_backup_properties::backup_fixtures::{
    list_server_device_ids, read_own_standing,
};
use crate::server_hosting_backup_properties::hosted_files::{
    is_port_free, list_left_server_files, loopback_address, read_record_port,
};
use crate::server_hosting_backup_properties::refused_keeping::{
    KeepingDevice, NO_ACCOUNT_REFUSAL, check_always_refused,
    start_keeping_device,
};
use crate::support::command_builders::prepare_workspace;
use crate::support::hosting_steps::start_hosting_device;
use crate::support::server_access::check_health_at;
use crate::support::server_backups::start_server_backup;
use crate::support::test_device::fail;
use crate::support::test_server::TestServer;
use crate::support::two_nodes::{RunnerJoin, pair_runner};

const REFUSAL_CASES: u32 = 2;
const FOUNDING_ROLES: [&str; 2] = ["client", "client_and_runner"];
const RUNNER_NAME: &str = "scripted-runner";
const WORKSPACE_NAME: &str = "acme";
const RUNNER_REFUSAL: &str =
    "only a client device can keep a backup of the app server";
const NO_BACKUPS_REFUSAL: &str = "the app server keeps no backups";
const ALREADY_KEEPING_REFUSAL: &str =
    "this device already keeps the app server";
const ACTIVE_STANDING: &str = "active";

proptest! {
    #![proptest_config(ProptestConfig::with_cases(REFUSAL_CASES))]

    #[test]
    fn test_start_server_backup_property_a_standalone_server_is_refused(
        role in select(FOUNDING_ROLES.to_vec()),
        attempt_count in 1_usize..3,
    ) {
        let server = TestServer::start().map_err(fail)?;
        let KeepingDevice { port, device } = start_keeping_device()?;
        device
            .create_account_with_role(&server, WORKSPACE_NAME, role)
            .map_err(fail)?;

        check_always_refused(attempt_count, NO_BACKUPS_REFUSAL, || {
            start_server_backup(&device)
        })?;

        let left_files = list_left_server_files(&device);
        prop_assert!(left_files.is_empty(), "{:?}", left_files);
        prop_assert!(is_port_free(port));
    }

    #[test]
    fn test_start_server_backup_property_a_runner_is_refused(
        attempt_count in 1_usize..3,
    ) {
        let prepared = prepare_workspace().map_err(fail)?;
        let KeepingDevice { port, device } = start_keeping_device()?;
        pair_runner(RunnerJoin {
            server_address: &prepared.server.address,
            client: &prepared.device,
            run_on_runner: &|command| device.run(command),
            workspace_id: &prepared.workspace_id,
            device_name: RUNNER_NAME,
        })
        .map_err(fail)?;

        check_always_refused(attempt_count, RUNNER_REFUSAL, || {
            start_server_backup(&device)
        })?;

        let left_files = list_left_server_files(&device);
        prop_assert!(left_files.is_empty(), "{:?}", left_files);
        prop_assert!(is_port_free(port));
    }

    #[test]
    fn test_start_server_backup_property_no_account_is_refused(
        attempt_count in 1_usize..3,
    ) {
        let KeepingDevice { port, device } = start_keeping_device()?;

        check_always_refused(attempt_count, NO_ACCOUNT_REFUSAL, || {
            start_server_backup(&device)
        })?;

        let left_files = list_left_server_files(&device);
        prop_assert!(left_files.is_empty(), "{:?}", left_files);
        prop_assert!(is_port_free(port));
    }
}

#[test]
fn test_start_server_backup_property_the_hosting_device_is_refused() {
    let Ok(hosting) = start_hosting_device() else {
        panic!("the device hosts the app server");
    };

    let refused = start_server_backup(&hosting.device);
    let refused_again = start_server_backup(&hosting.device);
    let health = check_health_at(&loopback_address(hosting.port));
    let listed = list_server_device_ids(&hosting.device);
    let standing = read_own_standing(&hosting.device);

    assert_eq!(refused, Err(ALREADY_KEEPING_REFUSAL.to_owned()));
    assert_eq!(refused_again, refused);
    assert_eq!(health, Ok(()));
    assert_eq!(listed.map(|device_ids| device_ids.len()), Ok(1));
    assert_eq!(standing, Ok(Value::from(ACTIVE_STANDING)));
    assert_eq!(read_record_port(&hosting.device), Ok(hosting.port));
}
