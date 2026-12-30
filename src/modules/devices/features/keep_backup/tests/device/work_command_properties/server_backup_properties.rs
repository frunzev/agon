use agon_modules::devices::SERVER_GROUP;
use proptest::prelude::*;
use proptest::test_runner::{Config, TestRunner};
use serde_json::{Value, json};

use crate::support::command_builders::prepare_workspace;
use crate::support::command_handler_properties::handler_desk::{
    NO_ACCOUNT_PROBLEM, read_own_device_id,
};
use crate::support::hosting_steps::{
    HostingDevice, read_hosted_address, read_status, start_hosting_device,
};
use crate::support::json_text::read_text;
use crate::support::property_failure::fail;
use crate::support::server_backups::{
    pair_client_at, start_server_backup, start_steady_backup_device,
    stop_server_backup,
};
use crate::support::test_device::TestDevice;
use crate::support::test_server::TestServer;
use crate::support::two_nodes::{RunnerJoin, pair_runner};
use crate::support::work_command_properties::work_desk::CheckOutcome;

const BACKUP_CASES: u32 = 2;
const MOST_ATTEMPTS: usize = 3;
const RUNNER_REFUSAL: &str =
    "only a client device can keep a backup of the app server";
const NO_BACKUPS_REFUSAL: &str = "the app server keeps no backups";
const NOT_KEEPING_REFUSAL: &str = "this device keeps no app server";
const HOSTED_SERVER_DIRECTORY: &str = "hosted-app-server";
const BACKUP_DEVICE_NAME: &str = "studio-mac";
const RUNNER_NAME: &str = "scripted-runner";

type AccountSetup = fn(&TestDevice) -> Result<TestServer, String>;

fn stay_without_account(_device: &TestDevice) -> Result<TestServer, String> {
    TestServer::start()
}

fn found_account(device: &TestDevice) -> Result<TestServer, String> {
    let server = TestServer::start()?;
    device.create_account_with_role(&server, "acme", "client")?;
    Ok(server)
}

fn join_as_runner(device: &TestDevice) -> Result<TestServer, String> {
    let founded = prepare_workspace()?;
    pair_runner(RunnerJoin {
        server_address: &founded.server.address,
        client: &founded.device,
        run_on_runner: &|command| device.run(command),
        workspace_id: &founded.workspace_id,
        device_name: RUNNER_NAME,
    })?;
    Ok(founded.server)
}

fn check_attempts<Check>(set_up_account: AccountSetup, check: Check)
where
    Check: Fn(&TestServer, &TestDevice, usize) -> CheckOutcome,
{
    let mut runner = TestRunner::new(Config::with_cases(BACKUP_CASES));
    let outcome = runner.run(&(1..=MOST_ATTEMPTS), |attempts| {
        let device = start_steady_backup_device().map_err(fail)?;
        let server = set_up_account(&device).map_err(fail)?;
        check(&server, &device, attempts)
    });
    assert!(outcome.is_ok(), "{outcome:?}");
}

fn has_hosted_directory(device: &TestDevice) -> bool {
    device
        .data_directory
        .path()
        .join(HOSTED_SERVER_DIRECTORY)
        .exists()
}

fn list_server_ids(app_servers: &Value) -> Vec<Value> {
    let mut device_ids = Vec::new();
    for server in app_servers["servers"]
        .as_array()
        .cloned()
        .unwrap_or_default()
    {
        device_ids.push(server["device_id"].clone());
    }
    device_ids.sort_by_key(ToString::to_string);
    device_ids
}

fn count_backup_requests(server: &TestServer) -> usize {
    let mut count = 0;
    for request in server.recorded_requests() {
        if request.path.starts_with(SERVER_GROUP) {
            count += 1;
        }
    }
    count
}

fn check_stop_refused_without_requests(
    server: &TestServer,
    device: &TestDevice,
    attempts: usize,
) -> CheckOutcome {
    let requests_before = count_backup_requests(server);

    for _ in 0..attempts {
        let refused = stop_server_backup(device);
        prop_assert_eq!(refused, Err(NOT_KEEPING_REFUSAL.to_owned()));
    }

    prop_assert_eq!(count_backup_requests(server), requests_before);
    Ok(())
}

#[test]
fn test_start_server_backup_property_a_runner_device_is_refused_at_once() {
    check_attempts(join_as_runner, |server, device, attempts| {
        let requests_before = count_backup_requests(server);

        for _ in 0..attempts {
            let refused = start_server_backup(device);
            prop_assert_eq!(refused, Err(RUNNER_REFUSAL.to_owned()));
        }

        prop_assert_eq!(count_backup_requests(server), requests_before);
        prop_assert!(!has_hosted_directory(device));
        Ok(())
    });
}

#[test]
fn test_start_server_backup_property_a_lone_server_keeps_no_backups() {
    check_attempts(found_account, |_server, device, attempts| {
        for _ in 0..attempts {
            let refused = start_server_backup(device);
            prop_assert_eq!(refused, Err(NO_BACKUPS_REFUSAL.to_owned()));
        }

        let stopped = stop_server_backup(device);
        prop_assert_eq!(stopped, Err(NOT_KEEPING_REFUSAL.to_owned()));
        prop_assert!(!has_hosted_directory(device));
        Ok(())
    });
}

#[test]
fn test_start_server_backup_property_a_device_without_account_is_refused() {
    check_attempts(stay_without_account, |_server, device, attempts| {
        for _ in 0..attempts {
            let refused = start_server_backup(device);
            prop_assert_eq!(refused, Err(NO_ACCOUNT_PROBLEM.to_owned()));
        }

        prop_assert!(!has_hosted_directory(device));
        Ok(())
    });
}

#[test]
fn test_stop_server_backup_property_keeping_nothing_sends_nothing() {
    check_attempts(found_account, check_stop_refused_without_requests);
}

#[test]
fn test_stop_server_backup_property_a_device_without_account_is_refused() {
    check_attempts(stay_without_account, |_server, device, attempts| {
        for _ in 0..attempts {
            let refused = stop_server_backup(device);
            prop_assert_eq!(refused, Err(NO_ACCOUNT_PROBLEM.to_owned()));
        }

        prop_assert!(!has_hosted_directory(device));
        Ok(())
    });
}

#[test]
fn test_stop_server_backup_property_a_runner_device_keeps_nothing() {
    check_attempts(join_as_runner, check_stop_refused_without_requests);
}

struct BackupPair {
    hosting: HostingDevice,
    backup: TestDevice,
}

fn pair_backup_device() -> Result<BackupPair, String> {
    let hosting = start_hosting_device()?;
    let workspace_id = read_text(&hosting.account, "/workspaces/0/id")?;
    let address = read_hosted_address(&hosting.device)?;
    let backup = start_steady_backup_device()?;
    pair_client_at(
        &hosting.device,
        &backup,
        &address,
        &workspace_id,
        BACKUP_DEVICE_NAME,
    )?;
    Ok(BackupPair { hosting, backup })
}

fn read_standing_and_servers(app_servers: &Value) -> (Value, Vec<Value>) {
    (
        app_servers["this_device"].clone(),
        list_server_ids(app_servers),
    )
}

fn read_status_servers(device: &TestDevice) -> Result<Value, String> {
    let status = read_status(device)?;
    Ok(status["app_servers"].clone())
}

#[test]
fn test_handle_server_backup_command_property_replies_the_fresh_group() {
    let mut runner = TestRunner::new(Config::with_cases(1));
    let outcome = runner.run(&(1..=2_usize), |cycles| {
        let pair = pair_backup_device().map_err(fail)?;
        let backup_id = json!(read_own_device_id(&pair.backup).map_err(fail)?);
        let hosting_id =
            json!(read_own_device_id(&pair.hosting.device).map_err(fail)?);

        for _ in 0..cycles {
            let started = start_server_backup(&pair.backup).map_err(fail)?;
            let started_status =
                read_status_servers(&pair.backup).map_err(fail)?;
            let stopped = stop_server_backup(&pair.backup).map_err(fail)?;
            let stopped_status =
                read_status_servers(&pair.backup).map_err(fail)?;

            prop_assert_eq!(&started["this_device"], "backup");
            let started_ids = list_server_ids(&started);
            prop_assert!(started_ids.contains(&backup_id));
            prop_assert!(started_ids.contains(&hosting_id));
            prop_assert_eq!(
                read_standing_and_servers(&started),
                read_standing_and_servers(&started_status)
            );
            prop_assert_eq!(&stopped["this_device"], "none");
            prop_assert_eq!(
                list_server_ids(&stopped),
                vec![hosting_id.clone()]
            );
            prop_assert_eq!(
                read_standing_and_servers(&stopped),
                read_standing_and_servers(&stopped_status)
            );
        }
        Ok(())
    });
    assert!(outcome.is_ok(), "{outcome:?}");
}
