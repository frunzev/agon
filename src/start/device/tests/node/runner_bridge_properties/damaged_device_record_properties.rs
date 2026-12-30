use proptest::prelude::*;
use serde_json::{Value, json};

use crate::node_runtime_properties::damage_reports::{
    check_damage_is_reported, check_fresh_set_up,
    check_hosting_computer_reports_damage, forget_and_set_up_again,
};
use crate::support::node_runtime_properties::damaged_server_records::{
    KIND_FIELD, RECORD_DAMAGED_KIND, read_status,
};
use crate::support::property_failure::fail;
use crate::support::runner_bridge_properties::damaged_device_records::{
    DamagedRecord, damaged_account_strategy, damaged_device_record_strategy,
    damaged_pending_join_strategy, damaged_server_group_strategy,
    start_with_damaged_device_record,
};

const DAMAGE_CASES: u32 = 2;

fn read_damaged_device_status(
    damaged: &DamagedRecord,
) -> Result<Value, TestCaseError> {
    let device = start_with_damaged_device_record(damaged).map_err(fail)?;
    read_status(&device).map_err(fail)
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(DAMAGE_CASES))]

    #[test]
    fn test_load_record_reporting_damage_property_a_damaged_account_shows(
        damaged in damaged_account_strategy(),
    ) {
        let status = read_damaged_device_status(&damaged)?;

        check_damage_is_reported(&status)?;
        prop_assert_eq!(&status["account"], &Value::Null);
    }

    #[test]
    fn test_load_record_reporting_damage_property_a_damaged_group_shows(
        damaged in damaged_server_group_strategy(),
    ) {
        let status = read_damaged_device_status(&damaged)?;

        check_damage_is_reported(&status)?;
        prop_assert!(status["account"].is_object(), "{}", status);
    }

    #[test]
    fn test_load_record_reporting_damage_property_forgetting_sets_up_again(
        damaged in damaged_device_record_strategy(),
    ) {
        let device =
            start_with_damaged_device_record(&damaged).map_err(fail)?;

        let damaged_status = read_status(&device).map_err(fail)?;
        let set_up = forget_and_set_up_again(&device)?;

        prop_assert_eq!(
            &damaged_status[KIND_FIELD],
            &json!(RECORD_DAMAGED_KIND)
        );
        check_fresh_set_up(&set_up)?;
    }

    #[test]
    fn test_load_record_reporting_damage_property_a_damaged_join_shows(
        damaged in damaged_pending_join_strategy(),
    ) {
        let status = read_damaged_device_status(&damaged)?;

        check_damage_is_reported(&status)?;
        prop_assert_eq!(&status["pending_join"], &Value::Null);
        prop_assert!(status["account"].is_object(), "{}", status);
    }

    #[test]
    fn test_load_record_reporting_damage_property_a_hosting_computer_too(
        damaged in damaged_device_record_strategy(),
    ) {
        check_hosting_computer_reports_damage(
            damaged.record_name,
            &damaged.damaged_bytes,
        )?;
    }
}
