use std::thread;
use std::time::Duration;

use proptest::prelude::*;

use crate::support::hosting_properties::hosting_desk::heavy_cases;
use crate::support::hosting_properties::logged_host::count_lines_starting;
use crate::support::property_failure::fail;
use crate::support::revocation_and_repository_properties::refusal_steps::{
    REMOVAL_LINE, refuse_a_process_backup,
};

const QUIET_PERIOD: Duration = Duration::from_secs(8);

proptest! {
    #![proptest_config(heavy_cases(1))]

    #[test]
    fn test_follow_leader_property_a_refusal_ends_keeping_once(
        _round in 0_u8..1,
    ) {
        let refused = refuse_a_process_backup().map_err(fail)?;

        thread::sleep(QUIET_PERIOD);
        let lines = refused.backup.host.stop().map_err(fail)?;

        prop_assert_eq!(count_lines_starting(&lines, REMOVAL_LINE), 1);
    }
}
