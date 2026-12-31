use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;
use serde_json::json;

use crate::support::requirements::container_network_steps::install_simulated_engine;
use crate::support::requirements::fleet::Fleet;
use crate::support::requirements::runner_quit_steps::wait_for_agent_at_work;
use crate::support::requirements::runners_steps::captured;
use crate::support::requirements::runners_world::RunnersWorld;
use crate::support::requirements::task_place_steps::{
    THIS_COMPUTER_LABEL, choose_only_offer, read_place,
};

pub fn offer_places(
    fleet: &mut Fleet,
    runner_name: &str,
    places: &[&str],
) -> Result<(), String> {
    let choice = json!({
        "command": "choose_agent_offers",
        "offers": places,
        "accepts_danger": true,
    });
    fleet.run_on_machine(runner_name, &choice).map(|_reply| ())
}

fn add_place(
    world: &mut RunnersWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let added_place = read_place(&captured(captures, 0)?)?;
    let runner_name = captured(captures, 1)?;
    wait_for_agent_at_work(world, 0)?;

    let fleet = world.fleet()?;
    let engine = install_simulated_engine(fleet, &runner_name)?;
    let offered_place = read_place(THIS_COMPUTER_LABEL)?;
    offer_places(fleet, &runner_name, &[offered_place, added_place])?;
    world.container_engine = Some(engine);
    Ok(())
}

fn take_other_places_back(
    world: &mut RunnersWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let runner_name = captured(captures, 0)?;
    let left_place = read_place(&captured(captures, 1)?)?;
    wait_for_agent_at_work(world, 0)?;
    choose_only_offer(world.fleet()?, &runner_name, left_place)
}

pub const PLACE_CHANGE_STEPS: &[StepDefinition<RunnersWorld>] = &[
    StepDefinition {
        pattern: "the user adds the place {string} on {string}",
        handler: add_place,
    },
    StepDefinition {
        pattern: "the user lets agents on {string} work only {string}",
        handler: take_other_places_back,
    },
];
