use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::requirement_files::load_requirement_feature;
use orchestration_requirements::scenario_running::{
    StepDefinition, run_tagged_scenarios,
};
use orchestration_requirements::step_pattern::StepCaptures;
use serde_json::json;

use crate::agent_starts::read_agent_starts;
use crate::agon_items::TASK_KIND;
use crate::agon_talk::AGON_KEY;
use crate::bound_features::{RUNNER_TAG, SERVER_TAG};
use crate::fleet_text::describe;
use crate::main_agent_world::MainAgentWorld;
use crate::runners_steps::captured;

pub const TASKS_FEATURE: &str = "tasks.feature";
const SEARCH_COMMAND: &str = "search_tasks";
const SEARCH_OPENING: &str = "show me the ";
const SEARCH_CLOSING: &str = " tasks";

fn save_both_tasks(
    world: &mut MainAgentWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    world.save_item(TASK_KIND, &captured(captures, 0)?)?;
    world.save_item(TASK_KIND, &captured(captures, 1)?)
}

fn ask_for_tasks(
    world: &mut MainAgentWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let request = captured(captures, 0)?;
    let words = request
        .strip_prefix(SEARCH_OPENING)
        .and_then(|rest| rest.strip_suffix(SEARCH_CLOSING))
        .ok_or_else(|| format!("Agon does not understand {request}"))?;
    let search = json!({ "command": SEARCH_COMMAND, "text": words });
    world.app_commands = world.hear_commands(&request, &[search])?;
    Ok(())
}

fn check_app_asked_to_search(
    world: &mut MainAgentWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let words = captured(captures, 0)?;
    let search = json!({ "command": SEARCH_COMMAND, "text": words });
    if world.app_commands != [search] {
        return Err(format!("Agon asked for {:?}", world.app_commands));
    }

    let records_folder = world.fleet()?.records_folder();
    let starts = read_agent_starts(records_folder, AGON_KEY)?;
    let taught_command = format!("- {SEARCH_COMMAND} {{\"text\": TEXT}}");
    if starts
        .iter()
        .any(|start| start.prompt.contains(&taught_command))
    {
        return Ok(());
    }
    Err(format!("Agon never learned {SEARCH_COMMAND}"))
}

pub const TASKS_STEPS: &[StepDefinition<MainAgentWorld>] = &[
    StepDefinition {
        pattern: "the tasks {string} and {string} exist",
        handler: save_both_tasks,
    },
    StepDefinition {
        pattern: "the user tells Agon {string}",
        handler: ask_for_tasks,
    },
    StepDefinition {
        pattern: "Agon asks the app to search the tasks for {string}",
        handler: check_app_asked_to_search,
    },
];

fn run_tasks_scenarios(tag: &str) -> Result<(), String> {
    let feature = load_requirement_feature(TASKS_FEATURE).map_err(describe)?;
    run_tagged_scenarios(&feature, tag, TASKS_STEPS, MainAgentWorld::default)
        .map_err(describe)
}

#[test]
fn tasks_server_scenarios_pass() -> Result<(), String> {
    run_tasks_scenarios(SERVER_TAG)
}

#[test]
fn tasks_runner_scenarios_pass() -> Result<(), String> {
    run_tasks_scenarios(RUNNER_TAG)
}
