use std::fmt::{Display, Formatter, Result as Written};

use agon_shared::changes::ChangeTopic;
use agon_shared::ids::{DeviceId, RunId};
use chrono::{DateTime, Utc};

use super::run_changes::cancel_run_record;
use super::runs::store_changed_run;
use crate::devices::{RunRecord, StoredState, append_notification};
use crate::tasks::shared::Task;

const STOPPED: &str = "Stopped";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StoppedWork {
    pub run_count: usize,
    pub job_count: usize,
}

impl StoppedWork {
    #[must_use]
    pub fn is_empty(self) -> bool {
        self.run_count == 0 && self.job_count == 0
    }
}

impl Display for StoppedWork {
    fn fmt(&self, text: &mut Formatter<'_>) -> Written {
        let Self {
            run_count,
            job_count,
        } = self;
        write!(
            text,
            "Stopped {run_count} running and {job_count} repeating"
        )
    }
}

pub fn stop_work_of(
    state: &mut StoredState,
    device_id: &DeviceId,
    now: DateTime<Utc>,
) -> StoppedWork {
    withdraw_requests_of(state, device_id);

    let mut stopped_runs = Vec::new();
    for record in state.runs.values() {
        if comes_from(state, record, device_id)
            && let Ok(stopped) = cancel_run_record(record, now)
        {
            stopped_runs.push(stopped);
        }
    }
    let run_count = stopped_runs.len();
    for stopped in stopped_runs {
        let run_id = stopped.run.id;
        store_changed_run(state, stopped, STOPPED);
        append_notification(state, ChangeTopic::Run { run_id });
    }

    let stopped_work = StoppedWork {
        run_count,
        job_count: count_jobs_of(state, device_id),
    };
    if !stopped_work.is_empty() {
        append_notification(state, ChangeTopic::Tasks);
    }
    stopped_work
}

#[must_use]
pub fn is_saved_by_revoked(state: &StoredState, task: &Task) -> bool {
    let saver_id = task.saved_by.as_ref();
    let saver = saver_id.and_then(|device_id| state.devices.get(device_id));
    saver.is_some_and(|saver| saver.revoked)
}

fn comes_from(
    state: &StoredState,
    record: &RunRecord,
    device_id: &DeviceId,
) -> bool {
    let task = state.tasks.get(&record.run.task_id);
    let saved_by = task.and_then(|task| task.saved_by.as_ref());
    let workflow = record.started_workflow.as_ref();
    let signature = workflow.and_then(|workflow| workflow.signature.as_ref());
    let signed_by = signature.map(|signature| &signature.signed_by);
    [Some(&record.run.started_by), saved_by, signed_by]
        .contains(&Some(device_id))
}

fn withdraw_requests_of(state: &mut StoredState, device_id: &DeviceId) {
    let mut has_changed = false;
    for approval in state.approvals.values_mut() {
        if approval.is_waiting() && &approval.requested_by == device_id {
            approval.is_withdrawn = true;
            has_changed = true;
        }
    }
    if has_changed {
        append_notification(state, ChangeTopic::Approvals);
    }
}

fn count_jobs_of(state: &StoredState, device_id: &DeviceId) -> usize {
    let tasks = state.tasks.values();
    tasks
        .filter(|task| task.schedule.is_some())
        .filter(|task| task.saved_by.as_ref() == Some(device_id))
        .count()
}
