use agon_shared::answering::{
    PathValue, ServerError, SignedRequest, parse_json_body,
};
use agon_shared::changes::{Change, ChangeTopic};
use agon_shared::ids::{DeviceId, WorkspaceId};
use agon_shared::policies::ApprovalPolicy;
use axum::Json;
use axum::extract::State;
use uuid::Uuid;

use crate::devices::{SharedServer, StoredState};
use crate::tasks::shared::ChangeWorkspaceApprovalPolicyRequest;
use crate::workspaces::{Workspace, WorkspaceProofs, change_approval_policy};

const AUTO_TEXT: &str = "Auto";
const ASK_ME_TEXT: &str = "Ask me";

pub async fn change_workspace_approval_policy(
    State(server): State<SharedServer>,
    PathValue(workspace_uuid): PathValue<Uuid>,
    request: SignedRequest,
) -> Result<Json<Workspace>, ServerError> {
    request.caller.require_client()?;
    let change_request: ChangeWorkspaceApprovalPolicyRequest =
        parse_json_body(&request.body)?;
    let workspace_id = WorkspaceId(workspace_uuid);
    let caller_id = &request.caller.device_id;
    let workspace = server.apply(caller_id, |state, _now| {
        store_approval_policy(state, caller_id, workspace_id, &change_request)
    })?;
    Ok(Json(workspace))
}

pub fn find_workspace_approval_policy(
    state: &StoredState,
    workspace_id: WorkspaceId,
) -> Result<ApprovalPolicy, ServerError> {
    let workspace = state
        .workspace_book
        .find(workspace_id)
        .ok_or(ServerError::NotFound("the workspace"))?;
    Ok(workspace.approval_policy)
}

pub fn find_workspace_proofs(
    state: &StoredState,
    workspace_id: WorkspaceId,
) -> Result<WorkspaceProofs, ServerError> {
    let workspace = state
        .workspace_book
        .find(workspace_id)
        .ok_or(ServerError::NotFound("the workspace"))?;
    Ok(workspace.proofs.clone())
}

fn store_approval_policy(
    state: &mut StoredState,
    caller_id: &DeviceId,
    workspace_id: WorkspaceId,
    request: &ChangeWorkspaceApprovalPolicyRequest,
) -> Result<Change<Workspace>, ServerError> {
    let approval_policy = request.approval_policy;
    let workspace = change_approval_policy(
        state,
        caller_id,
        workspace_id,
        approval_policy,
        request.proof.clone(),
    )?;

    let event_text = format!(
        "Set commands and pushes in workspace {} to {}",
        workspace.name,
        name_approval_policy(approval_policy)
    );
    Ok(Change::recorded(
        workspace,
        ChangeTopic::Workspaces,
        event_text,
    ))
}

const fn name_approval_policy(
    approval_policy: ApprovalPolicy,
) -> &'static str {
    match approval_policy {
        ApprovalPolicy::NeverAsk => AUTO_TEXT,
        ApprovalPolicy::AskBeforeRiskyActions => ASK_ME_TEXT,
    }
}
