use std::collections::BTreeSet;

use orchestration_core::chat_workspaces::list_chat_workspaces;
use orchestration_core::identifiers::{DeviceId, TaskId};

use crate::error::ServerError;
use crate::memberships::require_every_workspace;
use crate::stored_state::StoredState;

pub fn require_chat_access(
    state: &StoredState,
    device_id: &DeviceId,
    chat_id: TaskId,
) -> Result<(), ServerError> {
    let mut starter_ids = BTreeSet::new();
    for record in state.runs.values() {
        if record.run.task_id == chat_id {
            starter_ids.insert(&record.run.started_by);
        }
    }

    let is_never_started =
        starter_ids.is_empty() && state.tasks.contains_key(&chat_id);
    if is_never_started {
        let account_workspaces = state.workspaces.keys();
        return require_every_workspace(state, device_id, account_workspaces);
    }
    for starter_id in starter_ids {
        let chat_workspaces =
            list_chat_workspaces(state.devices.values(), starter_id);
        require_every_workspace(state, device_id, &chat_workspaces)?;
    }
    Ok(())
}
