use agon_shared::answering::ServerError;
use agon_shared::changes::Change;
use agon_shared::ids::{DeviceId, RunId};
use chrono::{DateTime, Utc};
use orchestration_core::device::RunnerTarget;
use orchestration_core::local_folders::find_folder_device;
use orchestration_core::run::{Run, RunFailure, RunStep, StepStatus};
use orchestration_core::run_lifecycle::{apply_step_status, is_step_finished};
use orchestration_core::run_routing::is_step_claimable;
use orchestration_core::task::Task;

use crate::abandoned_steps::is_gone_from_run;
use crate::device_registration::name_device;
use crate::run_starts::find_run_workflow;
use crate::runs::{find_run, store_changed_run};
use crate::server::Server;
use crate::step_targets::target_for_step;
use crate::stored_state::{RunRecord, StoredState};
use crate::task_places::find_task_project;

const FAILED_EVENT: &str = "Failed";

#[derive(Debug)]
struct StrandedStep {
    run_id: RunId,
    step: RunStep,
    reason: String,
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
    let failure = RunFailure {
        step_name: step.name,
        runner: step.runner,
        reason: stranded.reason,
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
            if let Some(reason) = find_stranding_reason(state, record, step) {
                return Some(StrandedStep {
                    run_id: record.run.id,
                    step: step.clone(),
                    reason,
                });
            }
        }
    }
    None
}

fn find_stranding_reason(
    state: &StoredState,
    record: &RunRecord,
    step: &RunStep,
) -> Option<String> {
    let workflow = find_run_workflow(state, record);
    let is_held = step.runner.is_some() && !is_step_finished(step.status);
    if !is_held && !is_step_claimable(&record.run, step, workflow) {
        return None;
    }

    let task = state.tasks.get(&record.run.task_id)?;
    let chosen_computer = match target_for_step(record, step, task, workflow) {
        RunnerTarget::SpecificRunner { device_id } => Some(device_id),
        _ => None,
    };
    let folder_computer = find_project_folder_device(state, task);
    let holder = step.runner.as_ref();
    for computer_id in [&chosen_computer, &folder_computer] {
        let Some(computer_id) = computer_id else {
            continue;
        };
        let is_held_elsewhere =
            holder.is_some_and(|holder_id| holder_id != computer_id);
        if is_gone_from_run(state, record, computer_id) && !is_held_elsewhere {
            let computer_name = name_device(state, computer_id);
            return Some(format!(
                "its computer {computer_name} runs no tasks here; let it run \
                 tasks or choose another one"
            ));
        }
    }

    let chosen_id = chosen_computer?;
    let folder_id = folder_computer?;
    if is_held || chosen_id == folder_id {
        return None;
    }
    let chosen_name = name_device(state, &chosen_id);
    let folder_name = name_device(state, &folder_id);
    Some(format!(
        "it is set to run on {chosen_name}, but the folder of its project is \
         on {folder_name}; choose {folder_name} or any runner"
    ))
}

fn find_project_folder_device(
    state: &StoredState,
    task: &Task,
) -> Option<DeviceId> {
    let project = find_task_project(state, task).ok()??;
    find_folder_device(&project.repositories).ok()?
}
