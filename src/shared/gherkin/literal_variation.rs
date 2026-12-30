use std::collections::BTreeMap;

use thiserror::Error;

use crate::feature_model::Scenario;
use crate::literal_replacement::replace_scenario_literals;

#[derive(Clone, Copy, Debug, Error, PartialEq, Eq)]
#[error("a literal to vary cannot be empty")]
pub struct EmptyLiteral;

pub fn vary_scenario_literals(
    scenario: &Scenario,
    replacements: &BTreeMap<String, String>,
) -> Result<Scenario, EmptyLiteral> {
    if replacements.contains_key("") {
        return Err(EmptyLiteral);
    }
    Ok(replace_scenario_literals(scenario, replacements))
}
