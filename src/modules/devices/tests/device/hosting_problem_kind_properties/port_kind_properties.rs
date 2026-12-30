use proptest::prelude::*;
use serde_json::json;

use crate::device::hosting_problem_kind_properties::kind_reading::{
    PORT_UNAVAILABLE_KIND, RECORD_DAMAGED_KIND, read_kind, read_problem,
};
use crate::support::node_leftover_properties::hosting_problem_steps::{
    HostingFailure, hosting_failure_strategy, read_status_on,
    start_after_failure,
};
use crate::support::property_failure::fail;

const PORT_CASES: u32 = 2;
const MOST_READS: usize = 3;
const PORT_REFUSAL_START: &str = "the app server cannot listen on port ";

proptest! {
    #![proptest_config(ProptestConfig::with_cases(PORT_CASES))]

    #[test]
    fn test_describe_failed_start_property_a_taken_port_is_port_unavailable(
        read_count in 1..=MOST_READS,
    ) {
        let failed =
            start_after_failure(&HostingFailure::TakenPort).map_err(fail)?;

        for _ in 0..read_count {
            let status = read_status_on(&failed.runtime).map_err(fail)?;

            prop_assert_eq!(read_kind(&status), json!(PORT_UNAVAILABLE_KIND));
            prop_assert!(status["account"].is_object(), "{}", status);
        }
    }

    #[test]
    fn test_describe_failed_start_property_the_kind_agrees_with_the_text(
        failure in hosting_failure_strategy(),
    ) {
        let failed = start_after_failure(&failure).map_err(fail)?;

        let status = read_status_on(&failed.runtime).map_err(fail)?;

        let problem = read_problem(&status);
        let problem_text = problem.as_str().unwrap_or_default();
        let names_a_port = problem_text.starts_with(PORT_REFUSAL_START);
        let kind = read_kind(&status);
        prop_assert_eq!(kind == json!(PORT_UNAVAILABLE_KIND), names_a_port);
        let is_damage = matches!(failure, HostingFailure::DamagedRecord(_));
        prop_assert_eq!(kind == json!(RECORD_DAMAGED_KIND), is_damage);
    }
}
