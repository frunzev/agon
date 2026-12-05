use std::collections::{BTreeMap, BTreeSet};

use orchestration_requirements::feature_model::Scenario;
use orchestration_requirements::literal_variation::vary_scenario_literals;
use orchestration_requirements::scenario_running::run_scenario;
use proptest::prelude::*;

use crate::communication_world::CommunicationWorld;
use crate::fleet_text::describe;
use crate::link_world::LinkWorld;
use crate::machine_communication_steps::{
    list_runner_steps, list_server_steps, load_bound_feature,
};

pub const PROPERTY_CASES: u32 = 4;
pub const MACHINE_PATTERN: &str = "[a-z]{3,8}-[a-z]{2,4}";
pub const NETWORK_PATTERN: &str = "[a-z]{3,8}";
pub const TITLE_PATTERN: &str = "[A-Z][a-z]{2,8} [a-z]{3,8}";
pub const SECRET_TEXT_PATTERN: &str = "[a-z]{3,8} [A-Z][a-z]{3,8}";
pub const WORKSPACE_PATTERN: &str = "[a-z]{3,8}";

fn find_scenario(scenario_name: &str) -> Result<Scenario, String> {
    let feature = load_bound_feature()?;
    for rule in feature.rules {
        for scenario in rule.scenarios {
            if scenario.name == scenario_name {
                return Ok(scenario);
            }
        }
    }
    Err(format!("no bound scenario is named {scenario_name}"))
}

fn vary_scenario(
    scenario_name: &str,
    literals: &[&str],
    replacements: &[String],
) -> Result<Scenario, String> {
    let mut replacement_map = BTreeMap::new();
    for (literal, replacement) in literals.iter().zip(replacements) {
        replacement_map.insert((*literal).to_owned(), replacement.clone());
    }
    let scenario = find_scenario(scenario_name)?;
    vary_scenario_literals(&scenario, &replacement_map).map_err(describe)
}

pub fn run_varied_server_scenario(
    scenario_name: &str,
    literals: &[&str],
    replacements: &[String],
) -> Result<(), String> {
    let varied = vary_scenario(scenario_name, literals, replacements)?;
    let mut world = CommunicationWorld::default();
    run_scenario(&varied, &list_server_steps(), &mut world).map_err(describe)
}

pub fn run_varied_runner_scenario(
    scenario_name: &str,
    literals: &[&str],
    replacements: &[String],
) -> Result<(), String> {
    let varied = vary_scenario(scenario_name, literals, replacements)?;
    let mut world = LinkWorld::default();
    run_scenario(&varied, &list_runner_steps(), &mut world).map_err(describe)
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
