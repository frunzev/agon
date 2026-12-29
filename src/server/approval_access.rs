use agon_modules::workspaces::is_workspace_member;
use agon_shared::answering::ServerError;
use agon_shared::ids::DeviceId;
use orchestration_core::approval::{ApprovalAction, ApprovalRequest};

use crate::library_access::{require_skill_change, require_workflow_change};
use crate::runs::{find_run, require_run_access};
use crate::stored_state::StoredState;

pub fn require_approval_access(
    state: &StoredState,
    caller_id: &DeviceId,
    approval: &ApprovalRequest,
) -> Result<(), ServerError> {
    if let ApprovalAction::ImproveSkill { skill_id, .. } = &approval.action
        && state.skills.contains_key(skill_id)
    {
        require_skill_change(state, caller_id, *skill_id)?;
    }
    if let ApprovalAction::SignWorkflow { workflow_id } = &approval.action
        && state.workflows.contains_key(workflow_id)
    {
        return require_workflow_change(state, caller_id, *workflow_id);
    }
    match approval.run_id {
        Some(run_id) => {
            require_run_access(state, caller_id, find_run(state, run_id)?)
        }
        None => {
            require_shared_workspace(state, caller_id, &approval.requested_by)
        }
    }
}

fn require_shared_workspace(
    state: &StoredState,
    caller_id: &DeviceId,
    runner_id: &DeviceId,
) -> Result<(), ServerError> {
    let runner = state
        .devices
        .get(runner_id)
        .ok_or(ServerError::NotFound("the device"))?;
    let mut workspace_ids = runner.workspaces.iter();
    if workspace_ids.any(|id| is_workspace_member(state, caller_id, *id)) {
        return Ok(());
    }
    Err(ServerError::Forbidden(
        "the device shares no workspace with the asking runner",
    ))
}
