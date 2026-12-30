use orchestration_requirements::requirement_files::load_requirement_feature;
use proptest::prelude::*;

use crate::support::error_description::describe;
use crate::support::requirements::bound_features::MAIN_AGENT_FEATURE;
use crate::support::requirements::communication_properties::PROPERTY_CASES;
use crate::support::requirements::scenario_variation::{
    distinct_values, run_varied_steps, vary_named_scenario,
};
use crate::talk_with_agon::device::requirements::main_agent_steps::list_main_agent_steps;

const NAME_PATTERN: &str = "\"[a-z]{4,10}\"";
const MESSAGE_PATTERN: &str = "\"[a-z]{3,8}( [a-z]{3,8}){1,4}\"";
const VALUE_PATTERNS: &[&str] = &[
    NAME_PATTERN,
    NAME_PATTERN,
    NAME_PATTERN,
    MESSAGE_PATTERN,
    MESSAGE_PATTERN,
];
const GOING_ON: &str = "The user goes on with a chat on the phone";
const GOING_ON_LITERALS: [&str; 5] = [
    "\"personal\"",
    "\"work\"",
    "\"phone\"",
    "\"fix the login bug in api\"",
    "\"add a test\"",
];
const STAYING_OUT: &str = "A device of one workspace does not open the chat";
const STAYING_OUT_LITERALS: [&str; 4] = [
    "\"personal\"",
    "\"work\"",
    "\"tablet\"",
    "\"fix the login bug in api\"",
];
const NO_SHRINKING: u32 = 0;

fn run_varied_chat(
    scenario_name: &str,
    literals: &[&str],
    replacements: &[String],
) -> Result<(), String> {
    let feature =
        load_requirement_feature(MAIN_AGENT_FEATURE).map_err(describe)?;
    let varied =
        vary_named_scenario(feature, scenario_name, literals, replacements)?;
    run_varied_steps(&varied, &list_main_agent_steps())
}

proptest! {
    #![proptest_config(ProptestConfig {
        cases: PROPERTY_CASES,
        max_shrink_iters: NO_SHRINKING,
        ..ProptestConfig::default()
    })]

    #[test]
    fn test_write_on_device_property_any_second_device_goes_on(
        values in distinct_values(VALUE_PATTERNS),
    ) {
        let outcome =
            run_varied_chat(GOING_ON, &GOING_ON_LITERALS, &values);

        prop_assert_eq!(outcome, Ok(()));
    }

    #[test]
    fn test_open_agon_on_device_property_a_device_of_one_place_stays_out(
        values in distinct_values(VALUE_PATTERNS),
    ) {
        let outcome =
            run_varied_chat(STAYING_OUT, &STAYING_OUT_LITERALS, &values);

        prop_assert_eq!(outcome, Ok(()));
    }
}
