use proptest::prelude::*;

use crate::communication_properties::{
    MACHINE_PATTERN, PROPERTY_CASES, TITLE_PATTERN, WORKSPACE_PATTERN,
    run_varied_runner_scenario,
};
use crate::scenario_variation::distinct_values;

const TWO_MACHINES: &[&str] = &[MACHINE_PATTERN, MACHINE_PATTERN];
const TITLE_TWO_MACHINES: &[&str] =
    &[TITLE_PATTERN, MACHINE_PATTERN, MACHINE_PATTERN];
const TITLE_WORKSPACE_MACHINE: &[&str] =
    &[TITLE_PATTERN, WORKSPACE_PATTERN, MACHINE_PATTERN];
const TITLE_MACHINE_WORKSPACE_MACHINE: &[&str] = &[
    TITLE_PATTERN,
    MACHINE_PATTERN,
    WORKSPACE_PATTERN,
    MACHINE_PATTERN,
];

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

    #[test]
    fn test_forgotten_trust_scenario_property_any_other_key_is_refused(
        values in distinct_values(TWO_MACHINES),
    ) {
        let outcome = run_varied_runner_scenario(
            "Trust is never remembered from an earlier connection",
            &["laptop", "office-pc"],
            &values,
        );
        prop_assert_eq!(outcome, Ok(()));
    }

    #[test]
    fn test_watch_for_lost_trust_property_a_revoked_watcher_is_cut_off(
        values in distinct_values(TWO_MACHINES),
    ) {
        let outcome = run_varied_runner_scenario(
            "A machine revoked mid-connection is cut off",
            &["laptop", "office-pc"],
            &values,
        );
        prop_assert_eq!(outcome, Ok(()));
    }

    #[test]
    fn test_live_watch_scenario_property_any_workspace_client_sees_the_log(
        values in distinct_values(TITLE_MACHINE_WORKSPACE_MACHINE),
    ) {
        let outcome = run_varied_runner_scenario(
            "A client of the workspace can watch the agent live",
            &["Fix login", "office-pc", "acme", "laptop"],
            &values,
        );
        prop_assert_eq!(outcome, Ok(()));
    }

    #[test]
    fn test_other_runner_scenario_property_no_runner_reads_another_run(
        values in distinct_values(TITLE_TWO_MACHINES),
    ) {
        let outcome = run_varied_runner_scenario(
            "A runner cannot read another runner's run",
            &["Fix login", "office-pc", "home-pc"],
            &values,
        );
        prop_assert_eq!(outcome, Ok(()));
    }

    #[test]
    fn test_outside_client_scenario_property_no_outsider_reads_the_run(
        values in distinct_values(TITLE_WORKSPACE_MACHINE),
    ) {
        let outcome = run_varied_runner_scenario(
            "A client outside the workspace cannot read the run",
            &["Fix login", "acme", "guest-laptop"],
            &values,
        );
        prop_assert_eq!(outcome, Ok(()));
    }
}
