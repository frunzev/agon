use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;

use crate::support::requirements::concurrent_task_steps::TASK_STEPS;
use crate::support::requirements::gone_computer_steps::GONE_COMPUTER_STEPS;
use crate::support::requirements::half_copy_steps::COPY_STEPS;
use crate::support::requirements::hidden_file_commit_steps::HIDDEN_FILE_COMMIT_STEPS;
use crate::support::requirements::long_log_steps::LONG_LOG_STEPS;
use crate::support::requirements::open_app_steps::OPEN_APP_STEPS;
use crate::support::requirements::place_change_steps::PLACE_CHANGE_STEPS;
use crate::support::requirements::runner_death_steps::DEATH_STEPS;
use crate::support::requirements::runner_pairing_steps::PAIRING_STEPS;
use crate::support::requirements::runner_quit_steps::QUIT_STEPS;
use crate::support::requirements::runner_restart_steps::RESTART_STEPS;
use crate::support::requirements::runners_world::RunnersWorld;
use crate::support::requirements::sandbox_rescue_steps::SANDBOX_RESCUE_STEPS;
use crate::support::requirements::saved_data_steps::SAVED_DATA_STEPS;
use crate::support::requirements::server_outage_steps::OUTAGE_STEPS;
use crate::support::requirements::task_place_steps::PLACE_STEPS;
use crate::support::requirements::unfinished_work_steps::UNFINISHED_WORK_STEPS;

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

pub fn captured_pair(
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
        LONG_LOG_STEPS,
        QUIT_STEPS,
        SANDBOX_RESCUE_STEPS,
        COPY_STEPS,
        DEATH_STEPS,
        OPEN_APP_STEPS,
        UNFINISHED_WORK_STEPS,
        HIDDEN_FILE_COMMIT_STEPS,
        RESTART_STEPS,
        OUTAGE_STEPS,
        PLACE_STEPS,
        PLACE_CHANGE_STEPS,
        GONE_COMPUTER_STEPS,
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
