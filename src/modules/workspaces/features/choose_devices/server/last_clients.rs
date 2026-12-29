use agon_shared::answering::ServerError;
use agon_shared::ids::{DeviceId, WorkspaceId};

use crate::shared::{WorkspaceState, name_member, name_workspace};

pub fn refuse_last_client(
    state: &impl WorkspaceState,
    device_id: &DeviceId,
    workspace_id: WorkspaceId,
) -> Result<(), ServerError> {
    let stays_open = state
        .list_members()
        .iter()
        .any(|member| member.id != device_id && member.opens(workspace_id));
    if stays_open {
        return Ok(());
    }
    Err(ServerError::Conflict(format!(
        "{} is the only client in workspace {}; \
         add another client first, or delete the workspace",
        name_member(state, device_id),
        name_workspace(state, workspace_id)
    )))
}
