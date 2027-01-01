use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;
use serde_json::json;

use super::sandbox_place_steps::check_agent_place;
use crate::device::requirements::agent_choice_world::AgentChoiceWorld;
use crate::support::requirements::agon_talk::{AGON_KEY, plan_answer};
use crate::support::requirements::listed_runners::wait_for_runner_online;
use crate::support::requirements::runner_process::StartingPlace;
use crate::support::requirements::runners_steps::captured;
use crate::support::requirements::task_place_steps::wait_for_offers;

const EVERY_PLACE: [&str; 2] = ["local_process", "container"];
const AGON_QUESTION: &str = "What is running?";
const AGON_ANSWER: &str = "Nothing is running.";

fn allow_every_place(
    world: &mut AgentChoiceWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let runner_name = captured(captures, 0)?;
    world.pair_with_sandbox(&runner_name, StartingPlace::Container)?;
    let fleet = world.fleet()?;
    let device_id = fleet.runner(&runner_name)?.device_id.clone();
    wait_for_runner_online(fleet, &device_id)?;
    let choice = json!({
        "command": "choose_agent_offers",
        "offers": EVERY_PLACE,
        "accepts_danger": true,
    });
    fleet.run_on_machine(&runner_name, &choice)?;
    wait_for_offers(fleet, &device_id, &EVERY_PLACE)
}

fn talk_to_agon(
    world: &mut AgentChoiceWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    world.agent_key = Some(AGON_KEY.to_owned());
    let fleet = world.fleet()?;
    plan_answer(fleet, AGON_KEY, AGON_ANSWER)?;
    fleet.run(&json!({
        "command": "start_agon_chat",
        "workspace_id": fleet.workspace_id,
        "message": AGON_QUESTION,
        "choice": { "agent": "claude_code" },
    }))?;
    Ok(())
}

pub const AGON_PLACE_STEPS: &[StepDefinition<AgentChoiceWorld>] = &[
    StepDefinition {
        pattern: "agents on {string} may work in the sandbox and without it",
        handler: allow_every_place,
    },
    StepDefinition {
        pattern: "the user talks to Agon",
        handler: talk_to_agon,
    },
    StepDefinition {
        pattern: "Agon itself works {string}",
        handler: check_agent_place,
    },
];
