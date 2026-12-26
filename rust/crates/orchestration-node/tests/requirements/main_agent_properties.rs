use std::collections::BTreeMap;

use orchestration_requirements::literal_variation::vary_scenario_literals;
use orchestration_requirements::requirement_files::load_requirement_feature;
use orchestration_requirements::scenario_running::run_scenario;
use proptest::prelude::*;

use crate::communication_properties::PROPERTY_CASES;
use crate::fleet_text::describe;
use crate::main_agent_steps::{MAIN_AGENT_FEATURE, list_main_agent_steps};
use crate::main_agent_world::MainAgentWorld;
use crate::scenario_variation::distinct_values;

const TITLE_PATTERN: &str = "[A-Z][a-z]{3,8} [a-z]{3,8}";
const TWO_TITLES: &[&str] = &[TITLE_PATTERN, TITLE_PATTERN];
const NO_SHRINKING: u32 = 0;

fn run_varied_example(
    scenario_name: &str,
    example_number: usize,
    replacements: &[(String, String)],
) -> Result<(), String> {
    let feature =
        load_requirement_feature(MAIN_AGENT_FEATURE).map_err(describe)?;
    let scenarios = feature.rules.into_iter().flat_map(|rule| rule.scenarios);
    let mut examples =
        scenarios.filter(|scenario| scenario.name.starts_with(scenario_name));
    let scenario = examples
        .nth(example_number)
        .ok_or_else(|| format!("{scenario_name} has too few examples"))?;

    let replacement_map: BTreeMap<String, String> =
        replacements.iter().cloned().collect();
    let varied = vary_scenario_literals(&scenario, &replacement_map)
        .map_err(describe)?;
    let mut world = MainAgentWorld::default();
    run_scenario(&varied, &list_main_agent_steps(), &mut world)
        .map_err(describe)
}

fn replace(literal: &str, replacement: &str) -> (String, String) {
    (literal.to_owned(), replacement.to_owned())
}

proptest! {
    #![proptest_config(ProptestConfig {
        cases: PROPERTY_CASES,
        max_shrink_iters: NO_SHRINKING,
        ..ProptestConfig::default()
    })]

    #[test]
    fn test_task_answer_property_changes_nothing_it_asks_for(
        values in distinct_values(TWO_TITLES),
    ) {
        let outcome = run_varied_example(
            "Agon changes nothing the user did not ask for",
            0,
            &[
                replace("Fix login", &values[0]),
                replace("Nightly check", &values[1]),
            ],
        );
        prop_assert_eq!(outcome, Ok(()));
    }
}
