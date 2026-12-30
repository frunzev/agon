use std::fs;

use proptest::prelude::*;
use proptest::sample::select;
use serde_json::Value;

use crate::support::hosting_steps::read_status;
use crate::support::property_failure::fail;
use crate::support::test_device::TestDevice;

const RECORD_CASES: u32 = 2;
const RECORD_FILE_NAMES: [&str; 3] =
    ["account.json", "server-group.json", "pending-join.json"];

proptest! {
    #![proptest_config(ProptestConfig::with_cases(RECORD_CASES))]

    #[test]
    fn test_load_record_reporting_damage_property_an_unreadable_one_is_told(
        file_name in select(RECORD_FILE_NAMES.to_vec()),
    ) {
        let device = TestDevice::start().map_err(fail)?;
        let before = read_status(&device).map_err(fail)?;
        let record_path = device.data_directory.path().join(file_name);

        fs::create_dir(&record_path).map_err(fail)?;
        let refused = read_status(&device);
        fs::remove_dir(&record_path).map_err(fail)?;
        let after = read_status(&device).map_err(fail)?;

        prop_assert!(refused.is_err(), "{refused:?}");
        prop_assert_eq!(&after["hosting_problem"], &Value::Null);
        prop_assert_eq!(after, before);
    }
}
