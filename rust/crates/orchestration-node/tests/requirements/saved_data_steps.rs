use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;
use serde_json::Value;

use crate::fleet_work::{
    CLAIM_LIMIT, ask_agent_to_log, find_step, release_agent, show_run,
    wait_for_step_status,
};
use crate::runners_steps::captured;
use crate::runners_world::RunnersWorld;
use crate::waiting::wait_for;

const FINISHED_RESULT_PREFIX: &str = "finished ";

fn finish_named_step(
    world: &mut RunnersWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    world.start_observing();
    let runner_name = captured(captures, 0)?;
    let label = captured(captures, 1)?;
    let (title, step) = world.label_running_step(&runner_name, &label)?;
    let run_id = world.task(&title)?.run_id.clone();
    let fleet = world.fleet()?;
    release_agent(fleet, &step.agent_key)?;
    wait_for_step_status(fleet, &run_id, &step.name, "done").map(|_run| ())
}

fn check_step_result(
    world: &mut RunnersWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let label = captured(captures, 0)?;
    let titles: Vec<String> = world.tasks.keys().cloned().collect();
    for title in titles {
        let Ok(step) = world.step_for_label(&title, &label) else {
            continue;
        };
        let run_id = world.task(&title)?.run_id.clone();
        let run = show_run(world.fleet()?, &run_id)?;
        let result =
            find_step(&run, &step.name).map(|shown| shown["result"].clone());
        let expected = Value::String(format!(
            "{FINISHED_RESULT_PREFIX}{}",
            step.agent_key
        ));
        if result != Some(expected) {
            return Err(format!(
                "the step {label} holds the result {result:?}"
            ));
        }
        return Ok(());
    }
    Err(format!("no task has the step {label}"))
}

fn agent_writes_log_line(
    world: &mut RunnersWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    world.start_observing();
    let title = world.last_task_title.clone().ok_or("no task runs")?;
    let step = world.first_unfinished_step(&title)?;
    ask_agent_to_log(world.fleet()?, &step.agent_key, &captured(captures, 0)?)
}

fn check_log_line(
    world: &mut RunnersWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let line_text = captured(captures, 0)?;
    let title = world.last_task_title.clone().ok_or("no task runs")?;
    let run_id = world.task(&title)?.run_id.clone();
    let fleet = world.fleet()?;
    wait_for(CLAIM_LIMIT, "the log line on the app server", || {
        let run = show_run(fleet, &run_id)?;
        let lines = run["log"].as_array().cloned().unwrap_or_default();
        let is_held =
            lines.iter().any(|line| line["text"] == line_text.as_str());
        Ok(is_held.then_some(()))
    })
}

pub const SAVED_DATA_STEPS: &[StepDefinition<RunnersWorld>] = &[
    StepDefinition {
        pattern: "{string} finishes the step {string}",
        handler: finish_named_step,
    },
    StepDefinition {
        pattern: "the app server holds the result of the step {string}",
        handler: check_step_result,
    },
    StepDefinition {
        pattern: "the app server still holds the result of the step {string}",
        handler: check_step_result,
    },
    StepDefinition {
        pattern: "its agent writes {string} to the log",
        handler: agent_writes_log_line,
    },
    StepDefinition {
        pattern: "the app server holds the log line {string}",
        handler: check_log_line,
    },
];
