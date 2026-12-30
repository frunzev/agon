use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;
use serde_json::json;

use crate::support::requirements::link_world::LinkWorld;
use crate::support::requirements::runners_steps::captured;

const OWN_NETWORK_ONLY: &str = "same_network_only";

fn set_up_new_runner(
    world: &mut LinkWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    world.fleet()?.pair_runner(&captured(captures, 0)?)
}

fn check_own_network_only(
    world: &mut LinkWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let runner_name = captured(captures, 0)?;
    let reading = json!({ "command": "network_reach" });
    let reach = world.fleet()?.run_on_machine(&runner_name, &reading)?;
    if reach == OWN_NETWORK_ONLY {
        return Ok(());
    }
    Err(format!("{runner_name} starts with the reach {reach}"))
}

pub const NETWORK_REACH_STEPS: &[StepDefinition<LinkWorld>] = &[
    StepDefinition {
        pattern: "the runner {string} was set up for the first time",
        handler: set_up_new_runner,
    },
    StepDefinition {
        pattern: "{string} connects only on its own network",
        handler: check_own_network_only,
    },
];
