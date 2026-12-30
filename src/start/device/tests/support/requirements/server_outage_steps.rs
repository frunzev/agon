use std::sync::Arc;
use std::thread;
use std::time::Duration;

use agon_modules::devices::StoredState;
use agon_shared::clock::SystemClock;
use agon_shared::ids::DeviceId;
use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;

use crate::support::requirements::fleet::Fleet;
use crate::support::requirements::fleet_work::{
    CLAIM_LIMIT, PlannedStep, ask_agent_to_log, release_agent, show_run,
    wait_for_step_status,
};
use crate::support::requirements::runner_restart_steps::{
    count_agent_starts, wait_for_more_agent_starts,
};
use crate::support::requirements::runners_steps::{captured, captured_pair};
use crate::support::requirements::runners_world::RunnersWorld;
use crate::support::waiting::wait_for;

const SENDING_TIME: Duration = Duration::from_secs(2);
const TWO_TASKS: u32 = 2;

#[derive(Clone, Debug)]
pub struct CutOffStep {
    run_id: String,
    step: PlannedStep,
}

fn find_cut_off_step(world: &RunnersWorld) -> Result<CutOffStep, String> {
    let cut_off_step = world.cut_off_step.clone();
    cut_off_step.ok_or_else(|| "the app server never stopped".to_owned())
}

fn stop_app_server(
    world: &mut RunnersWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    world.start_observing();
    let (run_id, step) = world.find_step_at_work()?;
    let fleet = world.fleet()?;
    wait_for_more_agent_starts(fleet, &step.agent_key, 0)?;
    fleet.server.stop();
    world.cut_off_step = Some(CutOffStep { run_id, step });
    Ok(())
}

fn agent_writes_meanwhile(
    world: &mut RunnersWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let agent_key = find_cut_off_step(world)?.step.agent_key;
    let line_text = captured(captures, 0)?;
    ask_agent_to_log(world.fleet()?, &agent_key, &line_text)?;
    thread::sleep(SENDING_TIME);
    Ok(())
}

fn agent_ends_meanwhile(
    world: &mut RunnersWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let agent_key = find_cut_off_step(world)?.step.agent_key;
    release_agent(world.fleet()?, &agent_key)?;
    thread::sleep(SENDING_TIME);
    Ok(())
}

fn start_app_server_again(
    world: &mut RunnersWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    world.fleet()?.server.restart(Arc::new(SystemClock))
}

fn count_log_lines(
    fleet: &Fleet,
    run_id: &str,
    line_text: &str,
) -> Result<usize, String> {
    let run = show_run(fleet, run_id)?;
    let lines = run["log"].as_array().cloned().unwrap_or_default();
    let held_lines = lines.iter().filter(|line| line["text"] == line_text);
    Ok(held_lines.count())
}

fn check_line_held_once(
    world: &mut RunnersWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let CutOffStep { run_id, step } = find_cut_off_step(world)?;
    let line_text = captured(captures, 0)?;
    let fleet = world.fleet()?;
    wait_for(CLAIM_LIMIT, "the log line on the app server", || {
        let line_count = count_log_lines(fleet, &run_id, &line_text)?;
        Ok((line_count > 0).then_some(()))
    })?;
    release_agent(fleet, &step.agent_key)?;
    wait_for_step_status(fleet, &run_id, &step.name, "done")?;

    let line_count = count_log_lines(fleet, &run_id, &line_text)?;
    if line_count != 1 {
        return Err(format!("the app server holds it {line_count} times"));
    }
    Ok(())
}

fn check_step_ends(
    world: &mut RunnersWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let label = captured(captures, 0)?;
    let title = world.last_task_title.clone().ok_or("no task runs")?;
    let step = world.step_for_label(&title, &label)?;
    let run_id = find_cut_off_step(world)?.run_id;
    let fleet = world.fleet()?;
    wait_for_step_status(fleet, &run_id, &step.name, "done").map(|_run| ())
}

fn check_started_once(
    world: &mut RunnersWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let agent_key = find_cut_off_step(world)?.step.agent_key;
    let start_count = count_agent_starts(world.fleet()?, &agent_key)?;
    if start_count != 1 {
        return Err(format!("the agent was started {start_count} times"));
    }
    Ok(())
}

fn pair_runner_for_two_tasks(
    world: &mut RunnersWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    world.fleet()?.slot_capacity = TWO_TASKS;
    world.pair_runner(&captured(captures, 0)?)
}

fn give_steps_to(state: &mut StoredState, run_id: &str, runner_id: &DeviceId) {
    for record in state.runs.values_mut() {
        if record.run.id.0.to_string() != run_id {
            continue;
        }
        for step in &mut record.run.steps {
            step.runner = Some(runner_id.clone());
        }
    }
}

fn lose_the_answer(
    world: &mut RunnersWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let (runner_name, title) = captured_pair(captures)?;
    world.start_observing();
    world.pause_every_runner()?;
    world.start_task(&title)?;

    let run_id = world.run_id(&title)?;
    let runner_id = DeviceId(world.device_id_of(&runner_name)?);
    let server = &mut world.fleet()?.server;
    server.rewrite_state(|state| give_steps_to(state, &run_id, &runner_id))?;
    world.resume_every_runner()
}

pub const OUTAGE_STEPS: &[StepDefinition<RunnersWorld>] = &[
    StepDefinition {
        pattern: "{string} can work on two tasks at a time",
        handler: pair_runner_for_two_tasks,
    },
    StepDefinition {
        pattern: "the answer that gives {string} the task {string} is lost",
        handler: lose_the_answer,
    },
    StepDefinition {
        pattern: "the app server cannot be reached",
        handler: stop_app_server,
    },
    StepDefinition {
        pattern: "the agent writes {string} meanwhile",
        handler: agent_writes_meanwhile,
    },
    StepDefinition {
        pattern: "the agent ends its work meanwhile",
        handler: agent_ends_meanwhile,
    },
    StepDefinition {
        pattern: "the app server answers again",
        handler: start_app_server_again,
    },
    StepDefinition {
        pattern: "the app server holds the encrypted log line {string} once",
        handler: check_line_held_once,
    },
    StepDefinition {
        pattern: "the step {string} ends",
        handler: check_step_ends,
    },
    StepDefinition {
        pattern: "the agent was started only once",
        handler: check_started_once,
    },
];
