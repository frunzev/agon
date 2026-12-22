use proptest::prelude::*;

use crate::communication_properties::{
    MACHINE_PATTERN, NETWORK_PATTERN, PROPERTY_CASES, SECRET_TEXT_PATTERN,
    TITLE_PATTERN, run_varied_server_scenario,
};
use crate::scenario_variation::distinct_values;

const ADDRESS_PATTERN: &str = "http://[a-z]{3,10}\\.example\\.(com|org|net)";
const OLDEST_ALLOWED_MINUTES: u32 = 5;
const OLDEST_TRIED_MINUTES: u32 = 60;
const ONE_MACHINE: &[&str] = &[MACHINE_PATTERN];
const TWO_MACHINES: &[&str] = &[MACHINE_PATTERN, MACHINE_PATTERN];
const MACHINE_TITLE_SECRET: &[&str] =
    &[MACHINE_PATTERN, TITLE_PATTERN, SECRET_TEXT_PATTERN];
const TITLE_SECRET: &[&str] = &[TITLE_PATTERN, SECRET_TEXT_PATTERN];
const TWO_MACHINES_TWO_NETWORKS_TITLE: &[&str] = &[
    MACHINE_PATTERN,
    MACHINE_PATTERN,
    NETWORK_PATTERN,
    NETWORK_PATTERN,
    TITLE_PATTERN,
];

proptest! {
    #![proptest_config(ProptestConfig::with_cases(PROPERTY_CASES))]

    #[test]
    fn test_sealed_details_scenario_property_no_plain_details_are_stored(
        values in distinct_values(MACHINE_TITLE_SECRET),
    ) {
        let outcome = run_varied_server_scenario(
            "The app server stores task details only as ciphertext",
            &["laptop", "Fix login", "use OAuth"],
            &values,
        );
        prop_assert_eq!(outcome, Ok(()));
    }

    #[test]
    fn test_unpaired_request_scenario_property_any_unpaired_is_refused(
        values in distinct_values(ONE_MACHINE),
    ) {
        let outcome = run_varied_server_scenario(
            "A request from an unpaired machine is refused",
            &["stranger"],
            &values,
        );
        prop_assert_eq!(outcome, Ok(()));
    }

    #[test]
    fn test_revoked_request_scenario_property_any_revoked_is_refused(
        values in distinct_values(ONE_MACHINE),
    ) {
        let outcome = run_varied_server_scenario(
            "A request from a revoked machine is refused",
            &["office-pc"],
            &values,
        );
        prop_assert_eq!(outcome, Ok(()));
    }

    #[test]
    fn test_forged_request_scenario_property_any_forgery_is_refused(
        values in distinct_values(ONE_MACHINE),
    ) {
        let outcome = run_varied_server_scenario(
            "A request with a forged signature is refused",
            &["laptop"],
            &values,
        );
        prop_assert_eq!(outcome, Ok(()));
    }

    #[test]
    fn test_replayed_request_scenario_property_older_than_window_is_refused(
        values in distinct_values(ONE_MACHINE),
        minutes in (OLDEST_ALLOWED_MINUTES + 1)..=OLDEST_TRIED_MINUTES,
    ) {
        let replacements = vec![values[0].clone(), minutes.to_string()];
        let outcome = run_varied_server_scenario(
            "A replayed old request is refused",
            &["laptop", "6"],
            &replacements,
        );
        prop_assert_eq!(outcome, Ok(()));
    }

    #[test]
    fn test_join_approval_scenario_property_no_join_before_approval(
        values in distinct_values(TWO_MACHINES),
    ) {
        let outcome = run_varied_server_scenario(
            "A machine joins only after approval on a trusted machine",
            &["laptop", "home-pc"],
            &values,
        );
        prop_assert_eq!(outcome, Ok(()));
    }

    #[test]
    fn test_network_task_scenario_property_any_task_runs_across(
        values in distinct_values(TWO_MACHINES_TWO_NETWORKS_TITLE),
    ) {
        let outcome = run_varied_server_scenario(
            "A task started on one network runs on another",
            &["laptop", "office-pc", "cafe", "office", "Fix login"],
            &values,
        );
        prop_assert_eq!(outcome, Ok(()));
    }

    #[test]
    fn test_unencrypted_address_scenario_property_any_remote_http_is_refused(
        address in ADDRESS_PATTERN,
        network in NETWORK_PATTERN,
    ) {
        let outcome = run_varied_server_scenario(
            "An unencrypted address is refused for another network",
            &["http://work.example.com", "office"],
            &[address, network],
        );
        prop_assert_eq!(outcome, Ok(()));
    }

    #[test]
    fn test_sealed_log_scenario_property_no_plain_log_is_stored(
        values in distinct_values(TITLE_SECRET),
    ) {
        let outcome = run_varied_server_scenario(
            "The app server holds agent logs only as ciphertext",
            &["Fix login", "tests pass"],
            &values,
        );
        prop_assert_eq!(outcome, Ok(()));
    }

    #[test]
    fn test_outside_role_scenario_property_no_runner_approves(
        values in distinct_values(ONE_MACHINE),
    ) {
        let outcome = run_varied_server_scenario(
            "A machine acting outside its role is refused",
            &["office-pc"],
            &values,
        );
        prop_assert_eq!(outcome, Ok(()));
    }
}
