use std::collections::BTreeMap;

use orchestration_requirements::literal_variation::vary_scenario_literals;
use orchestration_requirements::scenario_running::run_scenario;
use proptest::prelude::*;
use proptest::sample::select;

use crate::choose_agent::device::requirements::agent_choice_steps::{
    list_agent_choice_steps, load_agent_choice_feature,
};
use crate::device::requirements::agent_choice_world::AgentChoiceWorld;
use crate::support::error_description::describe;

const PROPERTY_CASES: u32 = 1;
const FOREIGN_MODELS: [&str; 6] = [
    "GPT-6.3 Astra",
    "GPT-6.2 Sol",
    "GPT-6.1 Terra",
    "Auto (Gemini 3)",
    "Gemini Pro",
    "Gemini Flash",
];

fn run_varied_example(
    scenario_start: &str,
    example_agent: &str,
    replacements: &[(&str, &str)],
) -> Result<(), String> {
    let feature = load_agent_choice_feature()?;
    let mut scenarios =
        feature.rules.into_iter().flat_map(|rule| rule.scenarios);
    let scenario = scenarios
        .find(|scenario| {
            let names_agent = scenario
                .steps
                .iter()
                .any(|step| step.text.contains(example_agent));
            scenario.name.starts_with(scenario_start) && names_agent
        })
        .ok_or_else(|| format!("no scenario starts {scenario_start}"))?;

    let mut replacement_map = BTreeMap::new();
    for (literal, replacement) in replacements {
        replacement_map
            .insert((*literal).to_owned(), (*replacement).to_owned());
    }
    let varied = vary_scenario_literals(&scenario, &replacement_map)
        .map_err(describe)?;
    let mut world = AgentChoiceWorld::default();
    run_scenario(&varied, &list_agent_choice_steps(), &mut world)
        .map_err(describe)
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(PROPERTY_CASES))]

    #[test]
    fn test_foreign_model_property_is_always_refused(
        model in select(&FOREIGN_MODELS[..]),
    ) {
        let outcome = run_varied_example(
            "A model of another agent is refused",
            "Claude Code",
            &[("GPT-6.2 Sol", model)],
        );
        prop_assert_eq!(outcome, Ok(()));
    }
}
