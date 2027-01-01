use std::fs;
use std::path::Path;
use std::thread;
use std::time::Duration;

use agon_modules::devices::{
    DeviceFiles, FileIdentityStore, HostedServerRecord, IdentityStore,
};
use agon_shared::encryption::DeviceIdentity;
use proptest::prelude::*;
use serde_json::Value;
use tempfile::TempDir;

use crate::keep_backup::device::hosting_properties::group_reading::load_group_saved_in;
use crate::support::error_description::describe;
use crate::support::free_port::pick_free_port;
use crate::support::hosting_properties::hosting_desk::{
    heavy_cases, hosting_configuration,
};
use crate::support::hosting_steps::{
    HOSTED_SERVER_RECORD, build_hosted_account_command,
};
use crate::support::node_process::{NodeProcess, ProcessSetup};
use crate::support::property_failure::fail;
use crate::support::server_hosting_backup_properties::runtime_steps::{
    host_on, start_runtime,
};

const PLAIN_IDENTITY_FILE_NAME: &str = "device-identity.key";
const IDENTITY_FILE_NAMES: [&str; 2] =
    ["device-identity.sealed", PLAIN_IDENTITY_FILE_NAME];
const FOUNDING_TERM_NUMBER: u64 = 1;
const KEEPER_ROUND: Duration = Duration::from_secs(7);

fn start_process(configuration: &Value) -> Result<NodeProcess, String> {
    NodeProcess::start(&ProcessSetup {
        configuration,
        environment: &[],
    })
}

fn host_without_identity(
    configuration: &Value,
    data_directory: &Path,
) -> Result<Value, String> {
    let process = start_process(configuration)?;
    for file_name in IDENTITY_FILE_NAMES {
        fs::create_dir(data_directory.join(file_name)).map_err(describe)?;
    }

    let answer = process.run(&build_hosted_account_command());
    for file_name in IDENTITY_FILE_NAMES {
        fs::remove_dir(data_directory.join(file_name)).map_err(describe)?;
    }
    answer
}

fn host_after_a_keeper_round(configuration: &Value) -> Result<Value, String> {
    let process = start_process(configuration)?;
    thread::sleep(KEEPER_ROUND);
    process.run(&build_hosted_account_command())
}

fn configure_host(data_directory: &Path) -> Result<Value, String> {
    let port = pick_free_port()?;
    Ok(hosting_configuration(data_directory, port))
}

fn leave_an_unfinished_setup(
    data_directory: &Path,
    port: u16,
) -> Result<(), String> {
    let identity = DeviceIdentity::generate().map_err(describe)?;
    let identity_path = data_directory.join(PLAIN_IDENTITY_FILE_NAME);
    FileIdentityStore::new(identity_path)
        .save_identity(&identity)
        .map_err(describe)?;
    let files = DeviceFiles::open(data_directory).map_err(describe)?;
    let record = HostedServerRecord { port };
    files.save_hosted_server(&record).map_err(describe)
}

fn expect_a_founded_group(data_directory: &Path) -> Result<(), TestCaseError> {
    let saved = load_group_saved_in(data_directory)?;
    let term_number = saved.term.map(|term| term.number);
    prop_assert_eq!(term_number, Some(FOUNDING_TERM_NUMBER));
    prop_assert_eq!(saved.members.len(), 1);
    Ok(())
}

proptest! {
    #![proptest_config(heavy_cases(1))]

    #[test]
    fn test_found_group_if_missing_property_a_late_account_founds_its_group(
        failed_attempts in 1_usize..3,
    ) {
        let data_directory = TempDir::new().map_err(describe).map_err(fail)?;
        let configuration =
            configure_host(data_directory.path()).map_err(fail)?;

        for _ in 0..failed_attempts {
            let refused =
                host_without_identity(&configuration, data_directory.path());
            prop_assert!(refused.is_err(), "{refused:?}");
            let is_hosting =
                data_directory.path().join(HOSTED_SERVER_RECORD).exists();
            prop_assert!(!is_hosting, "{refused:?}");
        }
        let account = host_after_a_keeper_round(&configuration);
        prop_assert!(account.is_ok(), "{account:?}");

        expect_a_founded_group(data_directory.path())?;
    }

    #[test]
    fn test_keep_server_group_property_a_kept_server_founds_a_late_group(
        restart_count in 1_usize..3,
    ) {
        let data_directory = TempDir::new().map_err(fail)?;
        let port = pick_free_port().map_err(fail)?;
        leave_an_unfinished_setup(data_directory.path(), port)
            .map_err(fail)?;
        for _ in 0..restart_count {
            let unfinished = start_runtime(data_directory.path(), port);
            drop(unfinished.map_err(fail)?);
        }

        let runtime =
            start_runtime(data_directory.path(), port).map_err(fail)?;
        host_on(&runtime).map_err(fail)?;

        expect_a_founded_group(data_directory.path())?;
    }
}
