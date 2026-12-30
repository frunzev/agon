use std::time::{Duration, Instant};

use proptest::prelude::*;
use serde_json::json;

use crate::support::hosting_properties::backup_group::start_and_take_over;
use crate::support::hosting_properties::hosting_desk::heavy_cases;
use crate::support::hosting_steps::read_status;
use crate::support::property_failure::fail;
use crate::support::test_device::TestDevice;

const LONGEST_OPENING: Duration = Duration::from_secs(15);

fn check_first_status(
    device: &TestDevice,
    expected_standing: &str,
) -> Result<(), TestCaseError> {
    let asked_at = Instant::now();
    let status = read_status(device).map_err(fail)?;
    let waited = asked_at.elapsed();
    let retry_server = json!({ "command": "retry_server" });
    let health = device.run(&retry_server).map_err(fail)?;

    prop_assert_eq!(&status["server_reachable"], true, "{:?}", waited);
    prop_assert!(status["account"].is_object(), "{status}");
    let standing = &status["app_servers"]["this_device"];
    prop_assert_eq!(standing, expected_standing);
    prop_assert_eq!(&health["reachable"], true, "{}", health);
    prop_assert!(waited <= LONGEST_OPENING, "{waited:?}");
    Ok(())
}

proptest! {
    #![proptest_config(heavy_cases(1))]

    #[test]
    fn test_wait_for_own_turn_property_every_start_opens_after_a_takeover(
        restart_count in 1_usize..4,
    ) {
        let mut taken_over = start_and_take_over().map_err(fail)?;

        for _ in 0..restart_count {
            let restarted = taken_over.backup.stop_and_start_again();
            taken_over.backup = restarted.map_err(fail)?;
            check_first_status(&taken_over.backup, "active")?;
        }

        let former_host =
            taken_over.former_host.start_again().map_err(fail)?;
        check_first_status(&former_host, "backup")?;
    }
}
