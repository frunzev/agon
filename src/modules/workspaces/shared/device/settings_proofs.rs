use agon_shared::encryption::{ItemProof, prove_item};
use agon_shared::ids::WorkspaceId;
use agon_shared::policies::{ApprovalPolicy, ProtectedFiles};
use chrono::Utc;

use super::{
    AccountServer, DeviceProblem, OwnKeys, RequestMethod, ServerRequest,
    ask_for,
};
use crate::workspaces::shared::{
    Workspace, WorkspaceApprovals, WorkspaceProofs, WorkspaceProtection,
};

const WORKSPACES: &str = "/workspaces";

pub async fn prove_approvals(
    session: &(impl AccountServer + OwnKeys),
    workspace_id: WorkspaceId,
    approval_policy: ApprovalPolicy,
) -> Result<ItemProof, DeviceProblem> {
    let approvals = WorkspaceApprovals {
        workspace_id,
        approval_policy,
        proof: read_proofs(session, workspace_id).await?.approval_policy,
    };
    Ok(prove_item(session.identity(), &approvals, Utc::now())?)
}

pub async fn prove_protection(
    session: &(impl AccountServer + OwnKeys),
    workspace_id: WorkspaceId,
    protected_files: &ProtectedFiles,
) -> Result<ItemProof, DeviceProblem> {
    let protection = WorkspaceProtection {
        workspace_id,
        protected_files: protected_files.clone(),
        proof: read_proofs(session, workspace_id).await?.protected_files,
    };
    Ok(prove_item(session.identity(), &protection, Utc::now())?)
}

async fn read_proofs(
    server: &impl AccountServer,
    workspace_id: WorkspaceId,
) -> Result<WorkspaceProofs, DeviceProblem> {
    let request = ServerRequest::without_body(RequestMethod::Get, WORKSPACES);
    let workspaces: Vec<Workspace> = ask_for(server, request).await?;
    let stored = workspaces
        .into_iter()
        .find(|workspace| workspace.id == workspace_id);
    Ok(stored.map(|workspace| workspace.proofs).unwrap_or_default())
}
