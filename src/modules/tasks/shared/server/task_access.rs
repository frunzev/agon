use agon_shared::answering::ServerError;
use agon_shared::ids::DeviceId;

use super::chat_access::require_chat_access;
use super::task_places::find_task_workspace;
use crate::devices::StoredState;
use crate::tasks::shared::{Task, TaskPlace};
use crate::workspaces::require_workspace_member;

pub fn require_task_access(
    state: &StoredState,
    device_id: &DeviceId,
    task: &Task,
) -> Result<(), ServerError> {
    let workspace_id = find_task_workspace(state, task)?;
    require_workspace_member(state, device_id, workspace_id)?;
    if matches!(task.place, TaskPlace::InWorkspace { .. }) {
        return require_chat_access(state, device_id, task.id);
    }
    Ok(())
}

pub fn describe_task_kind(task: &Task) -> &'static str {
    if task.schedule.is_some() {
        return "job";
    }
    "task"
}
