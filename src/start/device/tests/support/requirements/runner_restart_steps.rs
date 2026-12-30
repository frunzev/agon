use std::thread;
use std::time::{Duration, Instant};

use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;
use serde_json::Value;

use crate::support::requirements::agent_starts::read_agent_starts;
use crate::support::requirements::fleet::Fleet;
use crate::support::requirements::fleet_work::{
    CLAIM_LIMIT, find_step, show_run,
};
use crate::support::requirements::listed_runners::list_runners;
use crate::support::requirements::runners_steps::captured;
use crate::support::requirements::runners_world::RunnersWorld;
use crate::support::waiting::wait_for;

const WATCHING_TIME: Duration = Duration::from_secs(5);
const WATCHING_PAUSE: Duration = Duration::from_millis(200);

#[derive(Clone, Debug)]
pub struct RestartedStep {
    run_id: String,
    step_name: String,
    agent_key: String,
    earlier_start_count: usize,
}

pub fn count_agent_starts(
    fleet: &Fleet,
    agent_key: &str,
) -> Result<usize, String> {
    let starts = read_agent_starts(fleet.records_folder(), agent_key)?;
    Ok(starts.len())
}

pub fn wait_for_more_agent_starts(
    fleet: &Fleet,
    agent_key: &str,
    earlier_start_count: usize,
) -> Result<usize, String> {
    wait_for(CLAIM_LIMIT, "the agent to start", || {
        let start_count = count_agent_starts(fleet, agent_key)?;
        Ok((start_count > earlier_start_count).then_some(start_count))
    })
}

fn restart_runner(
    world: &mut RunnersWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    world.start_observing();
    let runner_name = captured(captures, 0)?;
    let (run_id, step) = world.find_step_at_work()?;

    let fleet = world.fleet()?;
    let earlier_start_count =
        wait_for_more_agent_starts(fleet, &step.agent_key, 0)?;
    fleet.runner_mut(&runner_name)?.kill();
    fleet.restart_machine(&runner_name)?;
    world.restarted_step = Some(RestartedStep {
        run_id,
        step_name: step.name,
        agent_key: step.agent_key,
        earlier_start_count,
    });
    Ok(())
}

fn is_runner_at_work(
    fleet: &Fleet,
    device_id: &Value,
) -> Result<bool, String> {
    let listed = list_runners(fleet)?;
    Ok(listed.iter().any(|entry| {
        let runner = &entry["runner"];
        let busy_slots = runner["slots_busy"].as_u64().unwrap_or_default();
        &runner["device_id"] == device_id
            && runner["online"] == true
            && busy_slots > 0
    }))
}

fn check_step_never_without_runner(
    world: &mut RunnersWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let restarted = world
        .restarted_step
        .clone()
        .ok_or("no runner started again")?;
    let fleet = world.fleet()?;
    wait_for_more_agent_starts(
        fleet,
        &restarted.agent_key,
        restarted.earlier_start_count,
    )?;

    let deadline = Instant::now() + WATCHING_TIME;
    while Instant::now() < deadline {
        let run = show_run(fleet, &restarted.run_id)?;
        let step = find_step(&run, &restarted.step_name)
            .ok_or("the task lost its step")?;
        let is_worked_on = step["status"] == "running"
            && is_runner_at_work(fleet, &step["runner"])?;
        if !is_worked_on {
            return Err(format!("no runner works on {step}"));
        }
        thread::sleep(WATCHING_PAUSE);
    }
    Ok(())
}

pub const RESTART_STEPS: &[StepDefinition<RunnersWorld>] = &[
    StepDefinition {
        pattern: concat!(
            "{string} stops and starts again ",
            "within a few seconds",
        ),
        handler: restart_runner,
    },
    StepDefinition {
        pattern: "the task never shows a step that no runner works on",
        handler: check_step_never_without_runner,
    },
];
