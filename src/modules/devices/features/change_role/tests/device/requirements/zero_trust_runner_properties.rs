use proptest::prelude::*;

use crate::support::requirements::communication_properties::{
    MACHINE_PATTERN, PROPERTY_CASES, run_varied_runner_scenario,
};
use crate::support::requirements::scenario_variation::distinct_values;

const TWO_MACHINES: &[&str] = &[MACHINE_PATTERN, MACHINE_PATTERN];

proptest! {
    #![proptest_config(ProptestConfig::with_cases(PROPERTY_CASES))]

    #[test]
    fn test_both_checks_scenario_property_a_calling_client_proves_itself(
        values in distinct_values(TWO_MACHINES),
    ) {
        let outcome = run_varied_runner_scenario(
            "Both machines prove who they are before any data \
             (laptop, office-pc)",
            &["laptop", "office-pc"],
            &values,
        );
        prop_assert_eq!(outcome, Ok(()));
    }

    #[test]
    fn test_both_checks_scenario_property_a_calling_runner_proves_itself(
        values in distinct_values(TWO_MACHINES),
    ) {
        let outcome = run_varied_runner_scenario(
            "Both machines prove who they are before any data \
             (office-pc, laptop)",
            &["office-pc", "laptop"],
            &values,
        );
        prop_assert_eq!(outcome, Ok(()));
    }
}
