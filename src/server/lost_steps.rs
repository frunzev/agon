use agon_shared::answering::ServerError;
use agon_shared::changes::Change;
use agon_shared::ids::DeviceId;
use chrono::{DateTime, Utc};
use orchestration_api::work::StepInWork;
use orchestration_core::run_lifecycle::{is_run_finished, is_step_finished};

use crate::server::Server;
use crate::step_release::release_steps;
use crate::stored_state::{RunRecord, StoredState};

#[derive(Clone, Copy, Debug)]
pub struct WorkReport<'report> {
    pub runner_id: &'report DeviceId,
    pub signed_at: DateTime<Utc>,
    pub steps_in_work: &'report [StepInWork],
}

pub fn requeue_steps_missing_in(
    server: &Server,
    report: WorkReport<'_>,
) -> Result<(), ServerError> {
    let lost_run =
        server.read(|state| Ok(find_run_missing_in(state, report)))?;
    if lost_run.is_none() {
        return Ok(());
    }

    loop {
        let released_step_count = server
            .apply(report.runner_id, |state, _now| {
                Ok(release_next_run_missing_in(state, report))
            })?;
        if released_step_count == 0 {
            return Ok(());
        }
    }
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

fn find_run_missing_in(
    state: &StoredState,
    report: WorkReport<'_>,
) -> Option<RunRecord> {
    state
        .runs
        .values()
        .find(|record| !find_steps_missing_in(record, report).is_empty())
        .cloned()
}

fn find_steps_missing_in(
    record: &RunRecord,
    report: WorkReport<'_>,
) -> Vec<String> {
    let mut missing_steps = Vec::new();
    for step_name in find_steps_held_by(record, report.runner_id) {
        let run_token = record.run_tokens.get(&step_name);
        let is_given_later = run_token
            .is_some_and(|run_token| run_token.claimed_at >= report.signed_at);
        let held_step = StepInWork {
            run_id: record.run.id,
            step_name,
        };
        if !is_given_later && !report.steps_in_work.contains(&held_step) {
            missing_steps.push(held_step.step_name);
        }
    }
    missing_steps
}

fn release_next_run_missing_in(
    state: &mut StoredState,
    report: WorkReport<'_>,
) -> Change<usize> {
    let Some(mut record) = find_run_missing_in(state, report) else {
        return Change::unchanged(0);
    };

    let step_names = find_steps_missing_in(&record, report);
    for step_name in &step_names {
        record
            .pinned_steps
            .insert(step_name.clone(), report.runner_id.clone());
    }
    release_steps(state, record, &step_names)
}
