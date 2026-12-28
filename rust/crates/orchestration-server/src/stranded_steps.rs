use chrono::{DateTime, Utc};
use orchestration_core::device::RunnerTarget;
use orchestration_core::identifiers::{DeviceId, RunId};
use orchestration_core::local_folders::find_folder_device;
use orchestration_core::run::{Run, RunFailure, RunStep, StepStatus};
use orchestration_core::run_lifecycle::{apply_step_status, is_step_finished};
use orchestration_core::run_routing::is_step_claimable;
use orchestration_core::task::Task;

use crate::abandoned_steps::{has_left_run, runs_no_tasks};
use crate::change::Change;
use crate::claims::target_for_step;
use crate::device_registration::name_device;
use crate::error::ServerError;
use crate::run_starts::find_run_workflow;
use crate::runs::{find_run, store_changed_run};
use crate::server::Server;
use crate::stored_state::{RunRecord, StoredState};
use crate::task_places::find_task_project;

const FAILED_EVENT: &str = "Failed";

#[derive(Debug)]
struct StrandedStep {
    run_id: RunId,
    step: RunStep,
    computer_id: DeviceId,
}

pub fn fail_stranded_steps(server: &Server) -> Result<(), ServerError> {
    let scheduler_id = server.device_id();
    loop {
        let is_step_found =
            server.apply(&scheduler_id, fail_next_stranded_step)?;
        if !is_step_found {
            return Ok(());
        }
    }
}

fn fail_next_stranded_step(
    state: &mut StoredState,
    now: DateTime<Utc>,
) -> Result<Change<bool>, ServerError> {
    let Some(stranded) = find_stranded_step(state) else {
        return Ok(Change::unchanged(false));
    };
    let record = find_run(state, stranded.run_id)?;
    let step = stranded.step;
    let failed_run =
        apply_step_status(&record.run, &step.name, StepStatus::Failed, now)?;
    let computer_name = name_device(state, &stranded.computer_id);
    let failure = RunFailure {
        step_name: step.name,
        runner: step.runner,
        reason: format!(
            "its computer {computer_name} runs no tasks here; let it run \
             tasks or choose another one"
        ),
        retry_runs_on_same_runner: false,
    };

    let failed_record = RunRecord {
        run: Run {
            failure: Some(failure),
            ..failed_run
        },
        ..record.clone()
    };
    let stored = store_changed_run(state, failed_record, FAILED_EVENT);
    Ok(Change {
        outcome: true,
        effect: stored.effect,
    })
}

fn find_stranded_step(state: &StoredState) -> Option<StrandedStep> {
    for record in state.runs.values() {
        for step in &record.run.steps {
            if let Some(computer_id) = find_gone_computer(state, record, step)
            {
                return Some(StrandedStep {
                    run_id: record.run.id,
                    step: step.clone(),
                    computer_id,
                });
            }
        }
    }
    None
}

fn find_gone_computer(
    state: &StoredState,
    record: &RunRecord,
    step: &RunStep,
) -> Option<DeviceId> {
    let workflow = find_run_workflow(state, record);
    let is_held = step.runner.is_some() && !is_step_finished(step.status);
    if !is_held && !is_step_claimable(&record.run, step, workflow) {
        return None;
    }

    let task = state.tasks.get(&record.run.task_id)?;
    let target = target_for_step(record, step, task, workflow);
    let holder = step.runner.as_ref();
    for computer_id in list_needed_computers(state, task, target) {
        let is_held_elsewhere =
            holder.is_some_and(|holder_id| *holder_id != computer_id);
        let is_gone = runs_no_tasks(state, &computer_id)
            || has_left_run(state, record, &computer_id);
        if is_gone && !is_held_elsewhere {
            return Some(computer_id);
        }
    }
    None
}

fn list_needed_computers(
    state: &StoredState,
    task: &Task,
    target: RunnerTarget,
) -> Vec<DeviceId> {
    let mut computers = Vec::new();
    if let RunnerTarget::SpecificRunner { device_id } = target {
        computers.push(device_id);
    }
    if let Ok(Some(project)) = find_task_project(state, task)
        && let Ok(Some(device_id)) = find_folder_device(&project.repositories)
    {
        computers.push(device_id);
    }
    computers
}
