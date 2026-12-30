use std::fs;

use proptest::prelude::*;
use serde_json::json;
use tempfile::TempDir;

use crate::node_runtime_properties::damage_reports::{
    check_damage_is_reported, check_fresh_set_up,
    check_hosting_computer_reports_damage, forget_and_set_up_again,
};
use crate::support::node_access_properties::access_node::{
    has_no_app_server, open_node,
};
use crate::support::node_runtime_properties::damaged_server_records::{
    SERVER_RECORD_NAME, damaged_server_record_strategy, read_status,
    server_record_in, start_with_damaged_record,
};
use crate::support::property_failure::fail;

const OPEN_CASES: u32 = 2;
const RUNTIME_CASES: u32 = 2;

proptest! {
    #![proptest_config(ProptestConfig::with_cases(OPEN_CASES))]

    #[test]
    fn test_open_property_a_damaged_server_record_still_opens(
        damaged_bytes in damaged_server_record_strategy(),
    ) {
        let data_directory = TempDir::new().map_err(fail)?;
        let record_path = server_record_in(data_directory.path());
        fs::write(record_path, &damaged_bytes).map_err(fail)?;

        let opened = open_node(&data_directory);

        let node = opened.map_err(fail)?;
        prop_assert!(has_no_app_server(&node));
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(RUNTIME_CASES))]

    #[test]
    fn test_open_property_a_damaged_server_record_is_reported_as_damage(
        damaged_bytes in damaged_server_record_strategy(),
    ) {
        let device =
            start_with_damaged_record(&damaged_bytes).map_err(fail)?;

        let status = read_status(&device).map_err(fail)?;

        check_damage_is_reported(&status)?;
        prop_assert!(status["account"].is_object(), "{}", status);
        prop_assert_eq!(&status["server_reachable"], &json!(false));
    }

    #[test]
    fn test_open_property_forgetting_a_damaged_server_record_sets_up_again(
        damaged_bytes in damaged_server_record_strategy(),
    ) {
        let device =
            start_with_damaged_record(&damaged_bytes).map_err(fail)?;

        let set_up = forget_and_set_up_again(&device)?;

        check_fresh_set_up(&set_up)?;
        let fresh_status = &set_up.fresh_status;
        prop_assert_eq!(&fresh_status["server_reachable"], &json!(true));
    }

    #[test]
    fn test_open_property_a_hosting_computer_reports_the_damaged_record(
        damaged_bytes in damaged_server_record_strategy(),
    ) {
        check_hosting_computer_reports_damage(
            SERVER_RECORD_NAME,
            &damaged_bytes,
        )?;
    }
}
