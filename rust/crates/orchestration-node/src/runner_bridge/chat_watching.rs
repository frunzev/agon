use orchestration_api::work::RunAssignment;
use orchestration_core::chat_workspaces::list_chat_workspaces;
use orchestration_core::device::Device;
use orchestration_core::identifiers::DeviceId;
use orchestration_core::task::TaskPlace;

pub(super) fn find_chat_starter(
    assignment: &RunAssignment,
) -> Option<DeviceId> {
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
