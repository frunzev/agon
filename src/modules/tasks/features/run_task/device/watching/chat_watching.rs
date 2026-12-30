use agon_shared::ids::DeviceId;

use crate::devices::Device;
use crate::tasks::shared::{RunAssignment, TaskPlace, list_chat_workspaces};

pub fn find_chat_starter(assignment: &RunAssignment) -> Option<DeviceId> {
    let place = &assignment.task.place;
    let is_chat = matches!(place, TaskPlace::InWorkspace { .. });
    is_chat.then(|| assignment.run.started_by.clone())
}

#[must_use]
pub fn may_watch_chat(
    account_devices: &[Device],
    starter_id: &DeviceId,
    watcher_id: &DeviceId,
) -> bool {
    let chat_workspaces = list_chat_workspaces(account_devices, starter_id);
    let watcher = account_devices
        .iter()
        .find(|device| device.id == *watcher_id);
    watcher.is_some_and(|watcher| {
        chat_workspaces
            .iter()
            .all(|workspace_id| watcher.workspaces.contains(workspace_id))
    })
}
