use proptest::prelude::*;

use crate::connect_devices::device::requirements::pairing_link_steps::list_pairing_steps;
use crate::support::requirements::bound_features::{
    PAIRING_FEATURE, load_bound_rules,
};
use crate::support::requirements::communication_properties::{
    MACHINE_PATTERN, PROPERTY_CASES,
};
use crate::support::requirements::scenario_variation::{
    distinct_values, run_varied_steps, vary_named_scenario,
};

const ONE_MACHINE: &[&str] = &[MACHINE_PATTERN];
const TWO_MACHINES: &[&str] = &[MACHINE_PATTERN, MACHINE_PATTERN];
const THREE_MACHINES: &[&str] =
    &[MACHINE_PATTERN, MACHINE_PATTERN, MACHINE_PATTERN];

fn run_with_machines(
    scenario_name: &str,
    literals: &[&str],
    machine_names: &[String],
) -> Result<(), String> {
    let feature = load_bound_rules(PAIRING_FEATURE)?;
    let varied =
        vary_named_scenario(feature, scenario_name, literals, machine_names)?;
    run_varied_steps(&varied, &list_pairing_steps())
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(PROPERTY_CASES))]

    #[test]
    fn test_server_announcement_property_a_listener_recognises_no_server(
        machine_names in distinct_values(ONE_MACHINE),
    ) {
        let outcome = run_with_machines(
            "A listener on the network cannot recognise the app server",
            &["laptop"],
            &machine_names,
        );
        prop_assert_eq!(outcome, Ok(()));
    }

    #[test]
    fn test_start_pairing_property_the_link_follows_a_moved_server(
        machine_names in distinct_values(TWO_MACHINES),
    ) {
        let outcome = run_with_machines(
            "The link holds the new address after the app server moved",
            &["laptop", "mini"],
            &machine_names,
        );
        prop_assert_eq!(outcome, Ok(()));
    }

    #[test]
    fn test_start_pairing_property_the_link_follows_a_takeover(
        machine_names in distinct_values(THREE_MACHINES),
    ) {
        let outcome = run_with_machines(
            "The link holds the address of a backup that took over",
            &["laptop", "desktop", "mini"],
            &machine_names,
        );
        prop_assert_eq!(outcome, Ok(()));
    }
}
