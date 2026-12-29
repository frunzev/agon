use orchestration_core::identifiers::{DeviceId, WorkspaceId};
use orchestration_core::workspace::Workspace;

use crate::error::ServerError;
use crate::memberships::require_workspace_member;
use crate::stored_state::StoredState;

pub fn find_member_workspace_mut<'state>(
    state: &'state mut StoredState,
    caller_id: &DeviceId,
    workspace_id: WorkspaceId,
) -> Result<&'state mut Workspace, ServerError> {
    require_workspace_member(state, caller_id, workspace_id)?;
    state
        .workspaces
        .get_mut(&workspace_id)
        .ok_or(ServerError::NotFound("the workspace"))
}
