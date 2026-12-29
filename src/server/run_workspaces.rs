use orchestration_core::identifiers::{DeviceId, WorkspaceId};

use crate::memberships::is_workspace_member;
use crate::runs::holds_step;
use crate::stored_state::{RunRecord, StoredState};
use crate::task_places::find_task_workspace;

pub fn find_run_workspace(
    state: &StoredState,
    record: &RunRecord,
) -> Option<WorkspaceId> {
    let task = state.tasks.get(&record.run.task_id)?;
    find_task_workspace(state, task).ok()
}

pub fn is_in_run_workspace(
    state: &StoredState,
    record: &RunRecord,
    device_id: &DeviceId,
) -> bool {
    find_run_workspace(state, record).is_some_and(|workspace_id| {
        is_workspace_member(state, device_id, workspace_id)
    })
}

pub fn works_on_run(
    state: &StoredState,
    record: &RunRecord,
    runner_id: &DeviceId,
) -> bool {
    holds_step(&record.run, runner_id)
        && is_in_run_workspace(state, record, runner_id)
}

pub fn is_run_runner(
    state: &StoredState,
    record: &RunRecord,
    runner_id: &DeviceId,
) -> bool {
    let is_pinned = record
        .pinned_steps
        .values()
        .any(|pinned_runner| pinned_runner == runner_id);
    let has_step = is_pinned || holds_step(&record.run, runner_id);
    has_step && is_in_run_workspace(state, record, runner_id)
}
