use proptest::prelude::*;

use crate::support::requirements::communication_properties::{
    MACHINE_PATTERN, PROPERTY_CASES, run_varied_runner_scenario,
};

proptest! {
    #![proptest_config(ProptestConfig::with_cases(PROPERTY_CASES))]

    #[test]
    fn test_ask_to_pair_property_an_unused_chip_stops_pairing(
        name in MACHINE_PATTERN,
    ) {
        let outcome = run_varied_runner_scenario(
            "A machine with secure hardware but a plain file key is refused",
            &["home-pc"],
            &[name],
        );
        prop_assert_eq!(outcome, Ok(()));
    }

    #[test]
    fn test_ask_to_pair_property_a_machine_without_chip_guards_its_key(
        name in MACHINE_PATTERN,
    ) {
        let outcome = run_varied_runner_scenario(
            "A machine without secure hardware pairs with a file key",
            &["build-server"],
            &[name],
        );
        prop_assert_eq!(outcome, Ok(()));
    }
}
