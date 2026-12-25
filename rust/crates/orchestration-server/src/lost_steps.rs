use orchestration_core::identifiers::DeviceId;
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
    loop {
        let released_step_count = server
            .apply(idle_runner_id, |state, _now| {
                Ok(release_next_lost_run(state, idle_runner_id))
            })?;
        if released_step_count == 0 {
            return Ok(());
        }
    }
}

fn find_run_held_by(
    state: &StoredState,
    runner_id: &DeviceId,
) -> Option<RunRecord> {
    state
        .runs
        .values()
        .find(|record| !find_steps_held_by(record, runner_id).is_empty())
        .cloned()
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

fn release_next_lost_run(
    state: &mut StoredState,
    runner_id: &DeviceId,
) -> Change<usize> {
    let Some(mut record) = find_run_held_by(state, runner_id) else {
        return Change::unchanged(0);
    };

    let step_names = find_steps_held_by(&record, runner_id);
    for step_name in &step_names {
        record
            .pinned_steps
            .insert(step_name.clone(), runner_id.clone());
    }
    release_steps(state, record, &step_names)
}
