use std::time::Duration;

use orchestration_api::work::CreateApprovalRequest;
use orchestration_core::approval::{ApprovalRequest, SignedDecision};
use orchestration_core::device::Device;
use orchestration_core::identifiers::{
    ApprovalId, WorkspaceId, generate_uuid,
};
use orchestration_runner::runner_server::GivenDecision;
use orchestration_security::decisions::verify_decision;

use super::file_readers::is_trusted_client;
use super::node_runner_server::NodeRunnerServer;
use super::transient_retry::retry_in_new_sessions;
use crate::content_sealing::seal_action;
use crate::node::DeviceSession;
use crate::node_error::NodeError;

const DECISION_CHECK_INTERVAL: Duration = Duration::from_secs(1);

pub(super) async fn wait_for_decision(
    server: &NodeRunnerServer,
    request: &CreateApprovalRequest,
) -> Result<GivenDecision, NodeError> {
    let node = server.node();
    let session = node.open_session()?;
    let workspace_id = find_asking_workspace(server, request)?;
    let workspace_key = session.keyring.key_for(workspace_id)?;
    let request = &CreateApprovalRequest {
        id: Some(ApprovalId(generate_uuid())),
        action: seal_action(&[workspace_key], &request.action)?,
        ..request.clone()
    };
    let mut approval_id = retry_in_new_sessions(node, |session| async move {
        let created = session.client().create_approval(request).await?;
        Ok(created.id)
    })
    .await?;

    loop {
        tokio::time::sleep(DECISION_CHECK_INTERVAL).await;
        let approval = retry_in_new_sessions(node, |session| async move {
            match read_approval(&session, approval_id).await? {
                Some(approval) => Ok(approval),
                None => session.client().create_approval(request).await,
            }
        })
        .await?;
        approval_id = approval.id;
        if approval.is_withdrawn {
            return Ok(None);
        }
        let Some(signed_decision) = &approval.decision else {
            continue;
        };

        if approval.run_id != request.run_id
            || approval.action != request.action
        {
            return Err(NodeError::UntrustedDecision(
                "the approval no longer matches the request".to_owned(),
            ));
        }
        let devices = retry_in_new_sessions(node, |session| async move {
            session.list_devices().await
        })
        .await?;
        verify_trusted_decision(
            &approval,
            signed_decision,
            &devices,
            workspace_id,
        )?;
        return Ok(Some(signed_decision.decision));
    }
}

fn find_asking_workspace(
    server: &NodeRunnerServer,
    request: &CreateApprovalRequest,
) -> Result<WorkspaceId, NodeError> {
    let run_id = request.run_id.ok_or_else(|| {
        NodeError::UntrustedDecision("no run asks for it".to_owned())
    })?;
    server.find_claimed_workspace(run_id)
}

async fn read_approval(
    session: &DeviceSession,
    approval_id: ApprovalId,
) -> Result<Option<ApprovalRequest>, NodeError> {
    let approvals = session.client().list_approvals().await?;
    let found_approval = approvals
        .into_iter()
        .find(|approval| approval.id == approval_id);
    Ok(found_approval)
}

fn verify_trusted_decision(
    approval: &ApprovalRequest,
    signed_decision: &SignedDecision,
    devices: &[Device],
    workspace_id: WorkspaceId,
) -> Result<(), NodeError> {
    let decider = devices.iter().find(|device| {
        device.id == signed_decision.decided_by
            && is_trusted_client(device, workspace_id)
    });
    let Some(decider) = decider else {
        return Err(NodeError::UntrustedDecision(
            "the decision comes from no trusted client device".to_owned(),
        ));
    };
    verify_decision(approval, signed_decision, &decider.signing_public_key)
        .map_err(|problem| NodeError::UntrustedDecision(problem.to_string()))
}
