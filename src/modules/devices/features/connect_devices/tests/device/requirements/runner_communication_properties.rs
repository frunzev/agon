use proptest::prelude::*;

use crate::support::requirements::communication_properties::{
    MACHINE_PATTERN, PROPERTY_CASES, run_varied_runner_scenario,
};
use crate::support::requirements::scenario_variation::distinct_values;

const TWO_MACHINES: &[&str] = &[MACHINE_PATTERN, MACHINE_PATTERN];
proptest! {
    #![proptest_config(ProptestConfig::with_cases(PROPERTY_CASES))]

    #[test]
    fn test_shared_network_scenario_property_any_pair_links_directly(
        values in distinct_values(TWO_MACHINES),
    ) {
        let outcome = run_varied_runner_scenario(
            "Machines on the same network link directly",
            &["laptop", "office-pc"],
            &values,
        );
        prop_assert_eq!(outcome, Ok(()));
    }

    #[test]
    fn test_set_moved_data_aside_property_any_machine_pairs_anew(
        values in distinct_values(TWO_MACHINES),
    ) {
        let outcome = run_varied_runner_scenario(
            "The new computer is paired as a device of its own",
            &["old-mac", "new-mac"],
            &values,
        );
        prop_assert_eq!(outcome, Ok(()));
    }

    #[test]
    fn test_wrong_key_scenario_property_any_impostor_is_refused(
        values in distinct_values(TWO_MACHINES),
    ) {
        let outcome = run_varied_runner_scenario(
            "A machine posing with the right address but a wrong key fails",
            &["laptop", "office-pc"],
            &values,
        );
        prop_assert_eq!(outcome, Ok(()));
    }

    #[test]
    fn test_altered_message_scenario_property_any_alteration_is_rejected(
        values in distinct_values(TWO_MACHINES),
    ) {
        let outcome = run_varied_runner_scenario(
            "A message altered on the way is rejected",
            &["laptop", "office-pc"],
            &values,
        );
        prop_assert_eq!(outcome, Ok(()));
    }
}
