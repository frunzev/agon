use proptest::prelude::*;

use crate::communication_properties::{
    MACHINE_PATTERN, NETWORK_PATTERN, PROPERTY_CASES, SECRET_TEXT_PATTERN,
    run_varied_runner_scenario,
};
use crate::scenario_variation::distinct_values;

const TWO_MACHINES: &[&str] = &[MACHINE_PATTERN, MACHINE_PATTERN];
const MACHINE_TWO_NETWORKS: &[&str] =
    &[MACHINE_PATTERN, NETWORK_PATTERN, NETWORK_PATTERN];
const TWO_MACHINES_TWO_NETWORKS: &[&str] = &[
    MACHINE_PATTERN,
    MACHINE_PATTERN,
    NETWORK_PATTERN,
    NETWORK_PATTERN,
];
const TWO_MACHINES_TWO_NETWORKS_SECRET: &[&str] = &[
    MACHINE_PATTERN,
    MACHINE_PATTERN,
    NETWORK_PATTERN,
    NETWORK_PATTERN,
    SECRET_TEXT_PATTERN,
];
const TWO_MACHINES_NETWORK: &[&str] =
    &[MACHINE_PATTERN, MACHINE_PATTERN, NETWORK_PATTERN];

proptest! {
    #![proptest_config(ProptestConfig::with_cases(PROPERTY_CASES))]

    #[test]
    fn test_portless_runner_scenario_property_any_runner_comes_online(
        values in distinct_values(MACHINE_TWO_NETWORKS),
    ) {
        let outcome = run_varied_runner_scenario(
            "A runner on another network connects with no router setup",
            &["home-pc", "office", "home"],
            &values,
        );
        prop_assert_eq!(outcome, Ok(()));
    }

    #[test]
    fn test_blocked_link_scenario_property_the_relay_carries_any_link(
        values in distinct_values(TWO_MACHINES_TWO_NETWORKS),
    ) {
        let outcome = run_varied_runner_scenario(
            "A blocked direct link falls back to the relay",
            &["laptop", "office-pc", "cafe", "office"],
            &values,
        );
        prop_assert_eq!(outcome, Ok(()));
    }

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
    fn test_relay_ciphertext_scenario_property_no_message_is_readable(
        values in distinct_values(TWO_MACHINES_TWO_NETWORKS_SECRET),
    ) {
        let outcome = run_varied_runner_scenario(
            "The relay sees only ciphertext",
            &["laptop", "office-pc", "cafe", "office", "use OAuth"],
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
    fn test_same_network_scenario_property_any_unpaired_is_refused(
        values in distinct_values(TWO_MACHINES_NETWORK),
    ) {
        let outcome = run_varied_runner_scenario(
            "Being on the same network grants no trust",
            &["stranger", "office-pc", "office"],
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
