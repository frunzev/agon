use orchestration_requirements::requirement_files::load_requirement_feature;
use orchestration_requirements::scenario_running::run_scenario;
use proptest::prelude::*;

use crate::run_task::device::requirements::tasks_steps::TASKS_STEPS;
use crate::support::error_description::describe;
use crate::support::requirements::bound_features::TASKS_FEATURE;
use crate::support::requirements::communication_properties::PROPERTY_CASES;
use crate::support::requirements::main_agent_world::MainAgentWorld;
use crate::support::requirements::scenario_variation::vary_named_scenario;

const SCENARIO_NAME: &str = "The user asks Agon to find tasks";
const WORDS_LITERAL: &str = "release";
const REQUEST_LITERAL: &str = "show me the release tasks";
const WORDS_PATTERN: &str = "[a-z]{3,8}( [a-z]{3,8})?";
const NO_SHRINKING: u32 = 0;

proptest! {
    #![proptest_config(ProptestConfig {
        cases: PROPERTY_CASES,
        max_shrink_iters: NO_SHRINKING,
        ..ProptestConfig::default()
    })]

    #[test]
    fn test_ask_for_tasks_property_searches_for_any_words(
        words in WORDS_PATTERN,
    ) {
        let feature = load_requirement_feature(TASKS_FEATURE);
        let varied = vary_named_scenario(
            feature.map_err(|problem| {
                TestCaseError::fail(describe(problem))
            })?,
            SCENARIO_NAME,
            &[REQUEST_LITERAL, WORDS_LITERAL],
            &[format!("show me the {words} tasks"), words],
        );
        let scenario = varied.map_err(TestCaseError::fail)?;
        let mut world = MainAgentWorld::default();
        let outcome = run_scenario(&scenario, TASKS_STEPS, &mut world);
        prop_assert_eq!(outcome.map_err(describe), Ok(()));
    }
}
