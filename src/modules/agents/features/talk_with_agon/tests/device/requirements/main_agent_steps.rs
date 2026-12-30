use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::requirement_files::load_requirement_feature;
use orchestration_requirements::scenario_running::{
    StepDefinition, run_tagged_scenarios,
};
use orchestration_requirements::step_pattern::StepCaptures;
use serde_json::json;

use super::main_agent_device_steps::DEVICE_STEPS;
use super::main_agent_file_steps::MAIN_AGENT_FILE_STEPS;
use super::main_agent_item_steps::{
    ITEM_STEPS, ask_for_the_project, create_requested, delete_requested,
    edit_requested, rename_requested,
};
use super::main_agent_run_checks::RUN_CHECK_STEPS;
use super::main_agent_run_steps::{
    RUN_STEPS, control_run, design_workflow, set_step_runner, start_open_item,
    start_workflow_in_project,
};
use super::main_agent_subscription_steps::{
    MAIN_AGENT_SUBSCRIPTION_STEPS, give_to_subscription_requested,
};
use crate::support::error_description::describe;
use crate::support::requirements::agon_items::{
    list_command, name_item, read_listed_items,
};
use crate::support::requirements::agon_talk::write_note;
use crate::support::requirements::bound_features::SERVER_TAG;
use crate::support::requirements::machine_communication_steps::join_step_tables;
use crate::support::requirements::main_agent_chat_checks::CHAT_CHECK_STEPS;
use crate::support::requirements::main_agent_chat_steps::{
    CHAT_STEPS, tell_all_to_commit, tell_oauth,
};
use crate::support::requirements::main_agent_state_answers::{
    ask_for_state, ask_what_is_running,
};
use crate::support::requirements::main_agent_workspace_steps::{
    OTHER_TASKS_REQUEST_OPENING, WORKSPACE_STEPS, ask_for_outside_work,
};
use crate::support::requirements::main_agent_world::MainAgentWorld;
use crate::support::requirements::runners_steps::captured;

pub use crate::support::requirements::bound_features::MAIN_AGENT_FEATURE;

const LIST_OPENING: &str = "which ";
const LIST_CLOSING: &str = "s do I have?";

fn tell_agon(
    world: &mut MainAgentWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let request = captured(captures, 0)?;
    match request.as_str() {
        "create a task to fix the tests" => {
            ask_for_the_project(world, &request)
        }
        "start this" => start_open_item(world, &request),
        "design a workflow to ship our app" => {
            design_workflow(world, &request)
        }
        "run ios-builder on mac-mini" => {
            set_step_runner(world, &request, "ios-builder", "mac-mini")
        }
        "start Release for the api project" => {
            start_workflow_in_project(world, &request, "api")
        }
        "start Fix login" => {
            control_run(world, &request, "start_task", "Fix login")
        }
        "cancel Fix login" => {
            control_run(world, &request, "cancel_run", "Fix login")
        }
        "retry Fix login" => {
            control_run(world, &request, "retry_run", "Fix login")
        }
        "tell Fix login to use OAuth" => {
            tell_oauth(world, &request, "Fix login")
        }
        "tell the login agent to use OAuth" => {
            let message = world.add_open_page(&request)?;
            tell_oauth(world, &message, "Fix login")
        }
        "tell both to commit their work" => {
            tell_all_to_commit(world, &request)
        }
        _ if request.starts_with(OTHER_TASKS_REQUEST_OPENING) => {
            ask_for_outside_work(world, &request)
        }
        _ => change_an_item(world, &request),
    }
}

fn change_an_item(
    world: &mut MainAgentWorld,
    request: &str,
) -> Result<(), String> {
    let is_handled = create_requested(world, request)?
        || give_to_subscription_requested(world, request)?
        || delete_requested(world, request)?
        || rename_requested(world, request)?;
    if is_handled {
        return Ok(());
    }
    edit_requested(world, request)
}

fn ask_agon(
    world: &mut MainAgentWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let question = captured(captures, 0)?;
    match question.as_str() {
        "what is running?" => ask_what_is_running(world, &question),
        "is it still running?" => ask_for_state(world, &question),
        _ => ask_for_names(world, &question),
    }
}

fn ask_for_names(
    world: &mut MainAgentWorld,
    question: &str,
) -> Result<(), String> {
    let kind = question
        .strip_prefix(LIST_OPENING)
        .and_then(|rest| rest.strip_suffix(LIST_CLOSING))
        .ok_or_else(|| format!("Agon does not understand {question}"))?;
    let look_up = list_command(world.fleet()?, kind);
    let listings = world.watch_commands(question, &[look_up])?;
    let label = world.known_item()?.label;
    let mut names = Vec::new();
    for item in read_listed_items(kind, &listings[0]) {
        let name = item.get("title").or_else(|| item.get("name"));
        let name = name.and_then(|name| name.as_str()).unwrap_or_default();
        let is_known = name == name_item(kind, &label);
        names.push(if is_known { label.as_str() } else { name }.to_owned());
    }
    let note = write_note(&json!({ "results": listings }));
    world.hear_words(&note, &names.join(", "))
}

pub const REQUEST_STEPS: &[StepDefinition<MainAgentWorld>] = &[
    StepDefinition {
        pattern: "the user tells Agon {string}",
        handler: tell_agon,
    },
    StepDefinition {
        pattern: "the user asks Agon {string}",
        handler: ask_agon,
    },
];

pub fn list_main_agent_steps() -> Vec<StepDefinition<MainAgentWorld>> {
    join_step_tables(&[
        REQUEST_STEPS,
        ITEM_STEPS,
        RUN_STEPS,
        RUN_CHECK_STEPS,
        CHAT_STEPS,
        CHAT_CHECK_STEPS,
        MAIN_AGENT_FILE_STEPS,
        MAIN_AGENT_SUBSCRIPTION_STEPS,
        WORKSPACE_STEPS,
        DEVICE_STEPS,
    ])
}

#[test]
fn main_agent_server_scenarios_pass() -> Result<(), String> {
    let feature =
        load_requirement_feature(MAIN_AGENT_FEATURE).map_err(describe)?;
    let steps = list_main_agent_steps();
    run_tagged_scenarios(&feature, SERVER_TAG, &steps, MainAgentWorld::default)
        .map_err(describe)
}
