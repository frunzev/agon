use orchestration_requirements::feature_model::Scenario;
use orchestration_requirements::scenario_running::run_scenario;

use crate::support::error_description::describe;
use crate::support::requirements::communication_world::CommunicationWorld;
use crate::support::requirements::link_world::LinkWorld;
use crate::support::requirements::machine_communication_steps::{
    list_runner_steps, list_server_steps, load_bound_feature,
};
use crate::support::requirements::scenario_variation::vary_named_scenario;

pub const PROPERTY_CASES: u32 = 1;
pub const MACHINE_PATTERN: &str = "[a-z]{3,8}-[a-z]{2,4}";
pub const NETWORK_PATTERN: &str = "[a-z]{3,8}";
pub const TITLE_PATTERN: &str = "[A-Z][a-z]{2,8} [a-z]{3,8}";
pub const SECRET_TEXT_PATTERN: &str = "[a-z]{3,8} [A-Z][a-z]{3,8}";
pub const WORKSPACE_PATTERN: &str = "[a-z]{3,8}";

fn vary_scenario(
    scenario_name: &str,
    literals: &[&str],
    replacements: &[String],
) -> Result<Scenario, String> {
    let feature = load_bound_feature()?;
    vary_named_scenario(feature, scenario_name, literals, replacements)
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
