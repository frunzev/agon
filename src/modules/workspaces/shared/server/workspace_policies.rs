use agon_shared::encryption::ItemProof;
use agon_shared::ids::{DeviceId, WorkspaceId};
use agon_shared::policies::{ApprovalPolicy, ProtectedFiles};
use agon_shared::refusals::Refusal;

use super::memberships::find_member_workspace_mut;
use super::workspace_state::WorkspaceState;
use crate::workspaces::shared::Workspace;

pub fn change_approval_policy(
    state: &mut impl WorkspaceState,
    caller_id: &DeviceId,
    workspace_id: WorkspaceId,
    approval_policy: ApprovalPolicy,
    proof: Option<ItemProof>,
) -> Result<Workspace, Refusal> {
    let workspace = find_member_workspace_mut(state, caller_id, workspace_id)?;
    workspace.approval_policy = approval_policy;
    workspace.proofs.approval_policy = proof;
    Ok(workspace.clone())
}

pub fn change_protected_files(
    state: &mut impl WorkspaceState,
    caller_id: &DeviceId,
    workspace_id: WorkspaceId,
    protected_files: &ProtectedFiles,
    proof: Option<ItemProof>,
) -> Result<Workspace, Refusal> {
    let workspace = find_member_workspace_mut(state, caller_id, workspace_id)?;
    workspace.protected_files = protected_files.clone();
    workspace.proofs.protected_files = proof;
    Ok(workspace.clone())
}
