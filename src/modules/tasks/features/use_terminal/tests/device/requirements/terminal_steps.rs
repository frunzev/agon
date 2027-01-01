use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::requirement_files::load_requirement_feature;
use orchestration_requirements::scenario_running::{
    StepDefinition, run_tagged_scenarios,
};
use orchestration_requirements::step_pattern::StepCaptures;

use crate::support::error_description::describe;
pub use crate::support::requirements::bound_features::TERMINAL_FEATURE;
use crate::support::requirements::bound_features::{RUNNER_TAG, SERVER_TAG};
use crate::support::requirements::runners_steps::captured;
use crate::support::requirements::terminal_world::{
    TerminalWorld, describe_opening,
};
use crate::use_terminal::device::requirements::terminal_access_steps::{
    allow_other_devices, ask_for_named_terminal, revoke_and_wait,
    stop_allowing_other_devices,
};
use crate::use_terminal::device::requirements::terminal_place_steps::{
    ask_for_task_terminal, check_user_told, lay_file_in_home_folder,
    offer_only_place_now, silence_sandbox, start_task_in_place,
};

const REFUSAL: &str = "not a trusted client";

fn pair_named_runners(
    world: &mut TerminalWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    for runner_name in &captures.texts {
        world.pair_runner(runner_name)?;
    }
    Ok(())
}

fn open_named_terminals(
    world: &mut TerminalWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    for runner_name in &captures.texts {
        world.open_terminal(runner_name)?;
    }
    Ok(())
}

fn open_terminal_from_task(
    world: &mut TerminalWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    world.open_task_terminal(&captured(captures, 0)?)
}

fn type_in_last_terminal(
    world: &mut TerminalWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let runner_name = world.last_runner()?;
    world.type_line(&runner_name, &captured(captures, 0)?)
}

fn type_in_both_terminals(
    world: &mut TerminalWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let runner_names: Vec<String> = world.terminals.keys().cloned().collect();
    for runner_name in runner_names {
        world.type_line(&runner_name, &captured(captures, 0)?)?;
    }
    Ok(())
}

fn ask_from_runner(
    world: &mut TerminalWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let asking_runner = captured(captures, 0)?;
    let asked_runner = captured(captures, 1)?;
    let fleet = world.fleet()?;
    let runner_id = fleet.runner(&asked_runner)?.device_id.clone();
    let opening = describe_opening(&runner_id);
    let outcome = fleet.run_on_machine(&asking_runner, &opening);
    world.request_outcome = Some(outcome);
    Ok(())
}

fn check_last_terminal_shows(
    world: &mut TerminalWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let runner_name = world.last_runner()?;
    world.wait_for_line(&runner_name, &captured(captures, 0)?)
}

fn check_named_terminal_shows(
    world: &mut TerminalWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    world.wait_for_line(&captured(captures, 0)?, &captured(captures, 1)?)
}

fn check_request_refused(
    world: &mut TerminalWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    check_refused_with(world, REFUSAL)
}

pub fn check_refused_with(
    world: &TerminalWorld,
    reason: &str,
) -> Result<(), String> {
    match &world.request_outcome {
        Some(Err(refusal)) if refusal.contains(reason) => Ok(()),
        outcome => Err(format!("the request ended as {outcome:?}")),
    }
}

fn check_task_folder_shown(
    world: &mut TerminalWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let watched = world.watched_run(&captured(captures, 0)?)?;
    let runner_name = captured(captures, 1)?;
    let task_folder = watched.wait_for_task_folder(world.fleet()?)?;
    let folder_text = task_folder.display().to_string();
    world.wait_for_line(&runner_name, &folder_text)
}

fn lose_app_server(
    world: &mut TerminalWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    world.fleet()?.server.stop();
    Ok(())
}

fn check_named_terminal_closes(
    world: &mut TerminalWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    world.wait_until_closed(&captured(captures, 0)?)
}

pub const TERMINAL_STEPS: &[StepDefinition<TerminalWorld>] = &[
    StepDefinition {
        pattern: "the runner {string} is paired",
        handler: pair_named_runners,
    },
    StepDefinition {
        pattern: "the runners {string} and {string} are paired",
        handler: pair_named_runners,
    },
    StepDefinition {
        pattern: "{string} lets other devices open its terminal",
        handler: allow_other_devices,
    },
    StepDefinition {
        pattern: "{string} and {string} let other devices open their \
                  terminals",
        handler: allow_other_devices,
    },
    StepDefinition {
        pattern: "{string} no longer lets other devices open its terminal",
        handler: stop_allowing_other_devices,
    },
    StepDefinition {
        pattern: "the user asks for a terminal on {string}",
        handler: ask_for_named_terminal,
    },
    StepDefinition {
        pattern: "the user opens a terminal on {string}",
        handler: open_named_terminals,
    },
    StepDefinition {
        pattern: "the user opens a terminal on {string} and on {string}",
        handler: open_named_terminals,
    },
    StepDefinition {
        pattern: "the user opens a terminal from the task {string}",
        handler: open_terminal_from_task,
    },
    StepDefinition {
        pattern: "the user types {string}",
        handler: type_in_last_terminal,
    },
    StepDefinition {
        pattern: "the user types {string} in both terminals",
        handler: type_in_both_terminals,
    },
    StepDefinition {
        pattern: "{string} asks to open a terminal on {string}",
        handler: ask_from_runner,
    },
    StepDefinition {
        pattern: "the terminal shows {string}",
        handler: check_last_terminal_shows,
    },
    StepDefinition {
        pattern: "the terminal of {string} shows {string}",
        handler: check_named_terminal_shows,
    },
    StepDefinition {
        pattern: "the app server stays out of reach for longer than a minute",
        handler: lose_app_server,
    },
    StepDefinition {
        pattern: "the user revokes {string} and waits a moment",
        handler: revoke_and_wait,
    },
    StepDefinition {
        pattern: "the terminal of {string} closes",
        handler: check_named_terminal_closes,
    },
    StepDefinition {
        pattern: "the request is refused",
        handler: check_request_refused,
    },
    StepDefinition {
        pattern: "the terminal shows the folder of {string} on {string}",
        handler: check_task_folder_shown,
    },
    StepDefinition {
        pattern: "the task {string} works {string} on the runner {string}",
        handler: start_task_in_place,
    },
    StepDefinition {
        pattern: "the sandbox on {string} stopped answering",
        handler: silence_sandbox,
    },
    StepDefinition {
        pattern: "the home folder of {string} holds the file {string} \
                  with {string}",
        handler: lay_file_in_home_folder,
    },
    StepDefinition {
        pattern: "the runner {string} now runs agents only {string}",
        handler: offer_only_place_now,
    },
    StepDefinition {
        pattern: "the user asks for the terminal of the task {string}",
        handler: ask_for_task_terminal,
    },
    StepDefinition {
        pattern: "the user is told {string}",
        handler: check_user_told,
    },
];

fn run_terminal_scenarios(tag: &str) -> Result<(), String> {
    let feature =
        load_requirement_feature(TERMINAL_FEATURE).map_err(describe)?;
    run_tagged_scenarios(&feature, tag, TERMINAL_STEPS, TerminalWorld::default)
        .map_err(describe)
}

#[test]
fn terminal_runner_scenarios_pass() -> Result<(), String> {
    run_terminal_scenarios(RUNNER_TAG)
}

#[test]
fn terminal_server_scenarios_pass() -> Result<(), String> {
    run_terminal_scenarios(SERVER_TAG)
}
