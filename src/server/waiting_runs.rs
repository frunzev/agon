use std::collections::BTreeSet;

use orchestration_api::work::StepInWork;
use orchestration_core::identifiers::{DeviceId, RunId, TaskId};
use orchestration_core::run::{Run, RunStatus};
use orchestration_core::run_lifecycle::is_step_taken_back;

use crate::stored_state::StoredState;

pub fn list_waiting_runs(
    state: &StoredState,
    runner_id: &DeviceId,
    steps_in_work: &[StepInWork],
) -> Vec<RunId> {
    let held_back_tasks =
        find_tasks_with_stopping_agents(state, runner_id, steps_in_work);
    let mut waiting_runs: Vec<&Run> = state
        .runs
        .values()
        .map(|record| &record.run)
        .filter(|run| is_waiting_for_runners(run.status))
        .filter(|run| !held_back_tasks.contains(&run.task_id))
        .collect();
    waiting_runs.sort_by_key(|run| (run.started_at, run.id));
    waiting_runs.iter().map(|run| run.id).collect()
}

fn is_waiting_for_runners(status: RunStatus) -> bool {
    matches!(
        status,
        RunStatus::Queued | RunStatus::Running | RunStatus::WaitingForApproval
    )
}

fn find_tasks_with_stopping_agents(
    state: &StoredState,
    runner_id: &DeviceId,
    steps_in_work: &[StepInWork],
) -> BTreeSet<TaskId> {
    let mut task_ids = BTreeSet::new();
    for step in steps_in_work {
        let Some(record) = state.runs.get(&step.run_id) else {
            continue;
        };
        if is_step_taken_back(&record.run, &step.step_name, runner_id) {
            task_ids.insert(record.run.task_id);
        }
    }
    task_ids
}
