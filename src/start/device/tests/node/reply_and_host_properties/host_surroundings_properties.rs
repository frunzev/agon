use std::process::Stdio;

use proptest::prelude::*;
use serde_json::{Value, json};
use tempfile::TempDir;

use crate::reply_and_host_properties::host_inputs::STATUS_COMMAND;
use crate::support::local_app_server::create_account_command;
use crate::support::property_failure::fail;
use crate::support::reply_and_host_properties::host_runs::{
    HostRun, describe_host, join_input_lines, parse_reply_lines,
    quiet_configuration, run_described_host,
};
use crate::support::test_device::UNREACHABLE_SERVER_ADDRESS;

const SURROUNDING_CASES: u32 = 2;
const SEARCH_PATH_VARIABLE: &str = "PATH";
const IDENTITY_FILE_NAMES: [&str; 2] =
    ["device-identity.key", "device-identity.sealed"];
const SETUP_CODE: &str = "000000";
const CURRENT_FOLDER_NAMES: [&str; 2] = ["", "."];

fn describe_detecting_input(data_directory: &TempDir) -> Vec<u8> {
    let mut configuration = quiet_configuration(data_directory);
    if let Some(settings) = configuration.as_object_mut() {
        settings.remove("runner");
    }
    let input_lines = [configuration.to_string(), STATUS_COMMAND.to_owned()];
    join_input_lines(&input_lines.map(String::into_bytes))
}

fn save_identity_in(relative_folder: &str) -> Result<(), TestCaseError> {
    let root = TempDir::new().map_err(fail)?;
    let mut configuration = quiet_configuration(&root);
    configuration["data_directory"] = json!(relative_folder);
    let account_command =
        create_account_command(UNREACHABLE_SERVER_ADDRESS, SETUP_CODE);
    let input_lines = [configuration, account_command]
        .map(|line| line.to_string().into_bytes());
    let mut host = describe_host(Stdio::piped());
    host.current_dir(root.path());

    let host_run = run_described_host(host, &join_input_lines(&input_lines))
        .map_err(fail)?;

    let replies = read_replies(&host_run)?;
    prop_assert_eq!(replies.len(), input_lines.len(), "{:?}", host_run);
    prop_assert_eq!(&replies[0]["ok"], &Value::Null, "{:?}", host_run);
    let data_directory = root.path().join(relative_folder);
    let is_saved = IDENTITY_FILE_NAMES
        .iter()
        .any(|file_name| data_directory.join(file_name).is_file());
    prop_assert!(is_saved, "{:?}", host_run);
    Ok(())
}

fn read_replies(host_run: &HostRun) -> Result<Vec<Value>, TestCaseError> {
    parse_reply_lines(host_run).map_err(fail)
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(SURROUNDING_CASES))]

    #[test]
    fn test_sync_parent_folder_property_relative_folders_keep_their_files(
        inner_folder in "[a-z]{1,8}(/[a-z]{1,8}){0,2}",
    ) {
        for current_folder_name in CURRENT_FOLDER_NAMES {
            save_identity_in(current_folder_name)?;
        }
        save_identity_in(&inner_folder)?;
    }

    #[test]
    fn test_is_program_on_path_property_no_search_path_finds_no_program(
        _round in 0_u8..1,
    ) {
        let data_directory = TempDir::new().map_err(fail)?;
        let input = describe_detecting_input(&data_directory);
        let mut without_path = describe_host(Stdio::piped());
        without_path.env_remove(SEARCH_PATH_VARIABLE);
        let mut with_empty_path = describe_host(Stdio::piped());
        with_empty_path.env(SEARCH_PATH_VARIABLE, "");

        let missing_run =
            run_described_host(without_path, &input).map_err(fail)?;
        let empty_run =
            run_described_host(with_empty_path, &input).map_err(fail)?;

        let missing_replies = read_replies(&missing_run)?;
        prop_assert!(missing_replies[1].get("ok").is_some());
        prop_assert_eq!(missing_replies, read_replies(&empty_run)?);
    }
}
