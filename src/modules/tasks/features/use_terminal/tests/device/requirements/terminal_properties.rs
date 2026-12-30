use orchestration_requirements::requirement_files::load_requirement_feature;
use orchestration_requirements::scenario_running::run_scenario;
use proptest::prelude::*;

use crate::support::error_description::describe;
use crate::support::requirements::bound_features::TERMINAL_FEATURE;
use crate::support::requirements::communication_properties::{
    MACHINE_PATTERN, PROPERTY_CASES,
};
use crate::support::requirements::scenario_variation::{
    distinct_values, vary_named_scenario,
};
use crate::support::requirements::terminal_world::TerminalWorld;
use crate::use_terminal::device::requirements::terminal_steps::TERMINAL_STEPS;

const TWO_MACHINES: &[&str] = &[MACHINE_PATTERN, MACHINE_PATTERN];
const MACHINE_LITERALS: [&str; 2] = ["office-pc", "home-pc"];
const NO_SHRINKING: u32 = 0;

fn run_with_machines(
    scenario_name: &str,
    machine_names: &[String],
) -> Result<(), String> {
    let feature =
        load_requirement_feature(TERMINAL_FEATURE).map_err(describe)?;
    let scenario = vary_named_scenario(
        feature,
        scenario_name,
        &MACHINE_LITERALS,
        machine_names,
    )?;
    let mut world = TerminalWorld::default();
    run_scenario(&scenario, TERMINAL_STEPS, &mut world).map_err(describe)
}

proptest! {
    #![proptest_config(ProptestConfig {
        cases: PROPERTY_CASES,
        max_shrink_iters: NO_SHRINKING,
        ..ProptestConfig::default()
    })]

    #[test]
    fn test_open_terminal_property_any_two_runners_stay_separate(
        machine_names in distinct_values(TWO_MACHINES),
    ) {
        let outcome = run_with_machines(
            "Terminals on two runners stay separate",
            &machine_names,
        );
        prop_assert_eq!(outcome, Ok(()));
    }

    #[test]
    fn test_open_terminal_property_no_runner_opens_one_on_another(
        machine_names in distinct_values(TWO_MACHINES),
    ) {
        let outcome = run_with_machines(
            "A runner cannot open a terminal on another runner",
            &machine_names,
        );
        prop_assert_eq!(outcome, Ok(()));
    }
}
