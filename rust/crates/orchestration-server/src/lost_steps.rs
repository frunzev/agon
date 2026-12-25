use orchestration_core::identifiers::{DeviceId, RunId};
use orchestration_core::run_lifecycle::{is_run_finished, is_step_finished};

use crate::change::Change;
use crate::error::ServerError;
use crate::server::Server;
use crate::step_release::release_steps;
use crate::stored_state::{RunRecord, StoredState};

pub fn requeue_steps_lost_by(
    server: &Server,
    idle_runner_id: &DeviceId,
) -> Result<(), ServerError> {
    let run_ids =
        server.read(|state| Ok(find_runs_held_by(state, idle_runner_id)))?;
    for run_id in run_ids {
        server.apply(idle_runner_id, |state, _now| {
            release_lost_steps(state, run_id, idle_runner_id)
        })?;
    }
    Ok(())
}

fn find_runs_held_by(state: &StoredState, runner_id: &DeviceId) -> Vec<RunId> {
    let mut run_ids = Vec::new();
    for (run_id, record) in &state.runs {
        if !find_steps_held_by(record, runner_id).is_empty() {
            run_ids.push(*run_id);
        }
    }
    run_ids
}

pub fn find_steps_held_by(
    record: &RunRecord,
    runner_id: &DeviceId,
) -> Vec<String> {
    let mut step_names = Vec::new();
    if is_run_finished(record.run.status) {
        return step_names;
    }
    for step in &record.run.steps {
        let is_held = step.runner.as_ref() == Some(runner_id);
        if is_held && !is_step_finished(step.status) {
            step_names.push(step.name.clone());
        }
    }
    step_names
}

fn release_lost_steps(
    state: &mut StoredState,
    run_id: RunId,
    runner_id: &DeviceId,
) -> Result<Change<usize>, ServerError> {
    let mut record = state
        .runs
        .get(&run_id)
        .cloned()
        .ok_or(ServerError::NotFound("the run"))?;
    let step_names = find_steps_held_by(&record, runner_id);
    if step_names.is_empty() {
        return Ok(Change::unchanged(0));
    }

    for step_name in &step_names {
        record
            .pinned_steps
            .insert(step_name.clone(), runner_id.clone());
    }
    Ok(release_steps(state, record, &step_names))
}
