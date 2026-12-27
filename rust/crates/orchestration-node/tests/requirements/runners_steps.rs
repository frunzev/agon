use orchestration_requirements::requirement_files::load_requirement_feature;
use orchestration_requirements::scenario_running::{
    StepDefinition, run_tagged_scenarios,
};
use orchestration_requirements::step_pattern::StepCaptures;

use crate::bound_features::SERVER_TAG;
use crate::concurrent_task_steps::TASK_STEPS;
use crate::fleet_text::describe;
use crate::runner_death_steps::DEATH_STEPS;
use crate::runner_pairing_steps::PAIRING_STEPS;
use crate::runner_restart_steps::RESTART_STEPS;
use crate::runners_world::RunnersWorld;
use crate::saved_data_steps::SAVED_DATA_STEPS;
use crate::task_place_steps::PLACE_STEPS;

pub const RUNNERS_FEATURE: &str = "runners.feature";

pub struct RunnerStep {
    pub runner_name: String,
    pub label: String,
    pub title: String,
}

pub fn captured_runner_step(
    captures: &StepCaptures,
) -> Result<RunnerStep, String> {
    Ok(RunnerStep {
        runner_name: captured(captures, 0)?,
        label: captured(captures, 1)?,
        title: captured(captures, 2)?,
    })
}

pub fn captured_runner_and_title(
    captures: &StepCaptures,
) -> Result<(String, String), String> {
    Ok((captured(captures, 0)?, captured(captures, 1)?))
}

pub fn captured(
    captures: &StepCaptures,
    position: usize,
) -> Result<String, String> {
    let text = captures.texts.get(position);
    text.cloned()
        .ok_or_else(|| format!("the step captures no text {position}"))
}

pub fn list_runner_steps() -> Vec<StepDefinition<RunnersWorld>> {
    let step_tables = [
        PAIRING_STEPS,
        TASK_STEPS,
        SAVED_DATA_STEPS,
        DEATH_STEPS,
        RESTART_STEPS,
        PLACE_STEPS,
    ];
    let mut steps = Vec::new();
    for step_table in step_tables {
        for step in step_table {
            steps.push(StepDefinition {
                pattern: step.pattern,
                handler: step.handler,
            });
        }
    }
    steps
}

#[test]
fn runners_server_scenarios_pass() -> Result<(), String> {
    let feature =
        load_requirement_feature(RUNNERS_FEATURE).map_err(describe)?;
    let steps = list_runner_steps();
    run_tagged_scenarios(&feature, SERVER_TAG, &steps, RunnersWorld::default)
        .map_err(describe)
}
