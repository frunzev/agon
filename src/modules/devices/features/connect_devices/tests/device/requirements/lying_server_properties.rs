use proptest::prelude::*;

use crate::support::requirements::communication_properties::{
    MACHINE_PATTERN, PROPERTY_CASES, run_varied_runner_scenario,
};
use crate::support::requirements::scenario_variation::distinct_values;

const ONE_MACHINE: &[&str] = &[MACHINE_PATTERN];
const TWO_MACHINES: &[&str] = &[MACHINE_PATTERN, MACHINE_PATTERN];
const THREE_MACHINES: &[&str] =
    &[MACHINE_PATTERN, MACHINE_PATTERN, MACHINE_PATTERN];

proptest! {
    #![proptest_config(ProptestConfig::with_cases(PROPERTY_CASES))]

    #[test]
    fn test_lying_server_property_no_made_up_device_gets_in(
        values in distinct_values(TWO_MACHINES),
    ) {
        let outcome = run_varied_runner_scenario(
            "A device the app server added by itself is refused",
            &["stranger", "office-pc"],
            &values,
        );
        prop_assert_eq!(outcome, Ok(()));
    }

    #[test]
    fn test_lying_server_property_no_swapped_keys_get_in(
        values in distinct_values(THREE_MACHINES),
    ) {
        let outcome = run_varied_runner_scenario(
            "A device whose keys were swapped is refused",
            &["laptop", "phone", "office-pc"],
            &values,
        );
        prop_assert_eq!(outcome, Ok(()));
    }

    #[test]
    fn test_lying_server_property_no_client_becomes_a_runner(
        values in distinct_values(ONE_MACHINE),
    ) {
        let outcome = run_varied_runner_scenario(
            "The app server cannot turn a client into a runner",
            &["laptop"],
            &values,
        );
        prop_assert_eq!(outcome, Ok(()));
    }

    #[test]
    fn test_lying_server_property_no_made_up_workspace_is_taken(
        values in distinct_values(ONE_MACHINE),
    ) {
        let outcome = run_varied_runner_scenario(
            "A workspace the app server made up is refused",
            &["laptop"],
            &values,
        );
        prop_assert_eq!(outcome, Ok(()));
    }

    #[test]
    fn test_lying_server_property_no_made_up_member_gets_a_terminal(
        values in distinct_values(ONE_MACHINE),
    ) {
        let outcome = run_varied_runner_scenario(
            "A device the app server put into a workspace is refused",
            &["guest"],
            &values,
        );
        prop_assert_eq!(outcome, Ok(()));
    }
}
