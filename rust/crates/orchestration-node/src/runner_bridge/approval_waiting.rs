use std::time::Duration;

use orchestration_api::work::CreateApprovalRequest;
use orchestration_core::approval::{
    ApprovalDecision, ApprovalRequest, SignedDecision,
};
use orchestration_core::device::Device;
use orchestration_core::identifiers::{ApprovalId, WorkspaceId};
use orchestration_security::decisions::verify_decision;

use super::file_readers::is_trusted_client;
use super::node_runner_server::NodeRunnerServer;
use super::transient_retry::retry_transient;
use crate::node_error::NodeError;
use crate::server_client::SignedServerClient;

const DECISION_CHECK_INTERVAL: Duration = Duration::from_secs(1);

pub(super) async fn wait_for_decision(
    server: &NodeRunnerServer,
    request: &CreateApprovalRequest,
) -> Result<ApprovalDecision, NodeError> {
    let session = server.node().open_session()?;
    let workspace_id = find_asking_workspace(server, request)?;
    let client = session.client();
    let created = retry_transient(|| client.create_approval(request)).await?;

    loop {
        tokio::time::sleep(DECISION_CHECK_INTERVAL).await;
        let approval =
            retry_transient(|| read_approval(&client, created.id)).await?;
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
        let devices = retry_transient(|| session.list_devices()).await?;
        verify_trusted_decision(
            &approval,
            signed_decision,
            &devices,
            workspace_id,
        )?;
        return Ok(signed_decision.decision);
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
    client: &SignedServerClient<'_>,
    approval_id: ApprovalId,
) -> Result<ApprovalRequest, NodeError> {
    let approvals = client.list_approvals().await?;
    let found_approval = approvals
        .into_iter()
        .find(|approval| approval.id == approval_id);
    found_approval.ok_or_else(|| NodeError::NotFound {
        kind: "approval",
        identifier: approval_id.0.to_string(),
    })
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
