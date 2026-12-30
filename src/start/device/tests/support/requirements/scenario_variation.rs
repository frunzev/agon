use std::collections::{BTreeMap, BTreeSet};

use orchestration_requirements::feature_model::{Feature, Scenario};
use orchestration_requirements::literal_variation::vary_scenario_literals;
use orchestration_requirements::scenario_running::{
    StepDefinition, run_scenario,
};
use proptest::prelude::*;

use crate::support::error_description::describe;

pub const TITLE_PATTERN: &str = "[A-Z][a-z]{3,8} [a-z]{3,8}";
pub const ONE_TITLE: &[&str] = &[TITLE_PATTERN];

pub fn find_named_scenario(
    feature: Feature,
    scenario_name: &str,
) -> Result<Scenario, String> {
    for rule in feature.rules {
        for scenario in rule.scenarios {
            if scenario.name == scenario_name {
                return Ok(scenario);
            }
        }
    }
    Err(format!("no scenario is named {scenario_name}"))
}

pub fn vary_named_scenario(
    feature: Feature,
    scenario_name: &str,
    literals: &[&str],
    replacements: &[String],
) -> Result<Scenario, String> {
    let mut replacement_map = BTreeMap::new();
    for (literal, replacement) in literals.iter().zip(replacements) {
        replacement_map.insert((*literal).to_owned(), replacement.clone());
    }
    let scenario = find_named_scenario(feature, scenario_name)?;
    vary_scenario_literals(&scenario, &replacement_map).map_err(describe)
}

pub fn run_varied_steps<World: Default>(
    scenario: &Scenario,
    steps: &[StepDefinition<World>],
) -> Result<(), String> {
    run_scenario(scenario, steps, &mut World::default()).map_err(describe)
}

fn are_distinct(values: &[String]) -> bool {
    let distinct: BTreeSet<String> =
        values.iter().map(|value| value.to_lowercase()).collect();
    distinct.len() == values.len()
}

pub fn distinct_values(
    patterns: &'static [&'static str],
) -> impl Strategy<Value = Vec<String>> {
    let strategies: Vec<&'static str> = patterns.to_vec();
    strategies
        .prop_filter("the values are distinct", |values| are_distinct(values))
}
