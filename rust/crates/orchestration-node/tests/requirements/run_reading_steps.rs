use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;
use serde_json::json;

use crate::fleet_text::read_text;
use crate::link_steps::require_name;
use crate::link_world::LinkWorld;
use crate::live_log::{describe_live_line, wait_for_live_line};
use crate::runners_steps::captured;
use crate::watched_runs::{
    WatchOutcome, plan_watched_step, read_watch_view, start_run_on,
};

const WORKSPACE_RUNNER_NAME: &str = "workspace-runner";
const OTHER_WORKSPACE_NAME: &str = "other-place";
const CLIENT_ROLE: &str = "client";
const TRUST_REFUSALS: [&str; 2] =
    ["the run belongs to another runner", "not a trusted client"];

fn start_watched_task(
    world: &mut LinkWorld,
    title: &str,
    runner_name: &str,
) -> Result<(), String> {
    let fleet = world.fleet()?;
    let watched =
        start_run_on(fleet, runner_name, title, plan_watched_step())?;
    world.trust.watched_run = Some(watched);
    Ok(())
}

fn start_task_in_workspace_on(
    world: &mut LinkWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    world.workspace_name = Some(captured(captures, 2)?);
    let title = captured(captures, 0)?;
    start_watched_task(world, &title, &captured(captures, 1)?)
}

fn start_task_on_runner(
    world: &mut LinkWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let title = captured(captures, 0)?;
    start_watched_task(world, &title, &captured(captures, 1)?)
}

fn start_task_in_workspace(
    world: &mut LinkWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    world.workspace_name = Some(captured(captures, 1)?);
    let title = captured(captures, 0)?;
    start_watched_task(world, &title, WORKSPACE_RUNNER_NAME)
}

fn place_client_in_workspace(
    world: &mut LinkWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    require_name(&captured(captures, 1)?, &world.workspace_name())?;
    world.client_name = Some(captured(captures, 0)?);
    Ok(())
}

fn place_client_outside_workspace(
    world: &mut LinkWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    require_name(&captured(captures, 1)?, &world.workspace_name())?;
    let fleet = world.fleet()?;
    let create = json!({
        "command": "create_workspace",
        "name": OTHER_WORKSPACE_NAME,
    });
    let other_workspace = fleet.run(&create)?;
    let other_workspace_id = read_text(&other_workspace, "/id")?;
    let client_name = captured(captures, 0)?;
    fleet.pair_machine_into(&client_name, CLIENT_ROLE, &other_workspace_id)
}

fn watch_as_client(
    world: &mut LinkWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let client_name = world.client_name.clone().unwrap_or_default();
    require_name(&captured(captures, 0)?, &client_name)?;
    let watched = world.trust.watched_run(&captured(captures, 1)?)?;
    let watch = watched.watch_command();
    let watching = read_watch_view(world.fleet()?.run(&watch));
    world.trust.watch_outcome = Some(watching);
    Ok(())
}

fn check_live_log_seen(
    world: &mut LinkWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let client_name = world.client_name.clone().unwrap_or_default();
    require_name(&captured(captures, 0)?, &client_name)?;
    if let Some(WatchOutcome::Refused(refusal)) = &world.trust.watch_outcome {
        return Err(format!("{client_name} could not watch: {refusal}"));
    }
    let watched = world.trust.watched_run.clone();
    let watched = watched.ok_or("no task runs")?;
    let line_text = describe_live_line(&watched.title);
    let fleet = world.fleet()?;
    let agent_key = &watched.step.agent_key;
    wait_for_live_line(fleet, &watched.run_id, agent_key, &line_text)
}

fn ask_to_watch_from(
    world: &mut LinkWorld,
    machine_name: &str,
    title: &str,
) -> Result<(), String> {
    let watched = world.trust.watched_run(title)?;
    let watch = watched.watch_command();
    let fleet = world.fleet()?;
    let reply = fleet.run_on_machine(machine_name, &watch);
    world.trust.watch_outcome = Some(read_watch_view(reply));
    Ok(())
}

fn ask_to_watch_as_runner(
    world: &mut LinkWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let runner_name = captured(captures, 0)?;
    world.fleet()?.pair_runner(&runner_name)?;
    ask_to_watch_from(world, &runner_name, &captured(captures, 1)?)
}

fn ask_to_watch_as_machine(
    world: &mut LinkWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let machine_name = captured(captures, 0)?;
    ask_to_watch_from(world, &machine_name, &captured(captures, 1)?)
}

fn check_watch_refused(
    world: &mut LinkWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    match &world.trust.watch_outcome {
        Some(WatchOutcome::Refused(reason))
            if TRUST_REFUSALS.iter().any(|known| reason.contains(known)) =>
        {
            Ok(())
        }
        outcome => Err(format!("the watch ended as {outcome:?}")),
    }
}

pub const RUN_READING_STEPS: &[StepDefinition<LinkWorld>] = &[
    StepDefinition {
        pattern: "the task {string} runs on {string} in the workspace \
                  {string}",
        handler: start_task_in_workspace_on,
    },
    StepDefinition {
        pattern: "the task {string} runs on the runner {string}",
        handler: start_task_on_runner,
    },
    StepDefinition {
        pattern: "the task {string} runs in the workspace {string}",
        handler: start_task_in_workspace,
    },
    StepDefinition {
        pattern: "the client {string} is in {string}",
        handler: place_client_in_workspace,
    },
    StepDefinition {
        pattern: "the client {string} is not in {string}",
        handler: place_client_outside_workspace,
    },
    StepDefinition {
        pattern: "{string} watches the run of {string}",
        handler: watch_as_client,
    },
    StepDefinition {
        pattern: "{string} sees the agent's live log",
        handler: check_live_log_seen,
    },
    StepDefinition {
        pattern: "the runner {string} asks to watch the run of {string}",
        handler: ask_to_watch_as_runner,
    },
    StepDefinition {
        pattern: "{string} asks to watch the run of {string}",
        handler: ask_to_watch_as_machine,
    },
    StepDefinition {
        pattern: "the request is refused",
        handler: check_watch_refused,
    },
];
