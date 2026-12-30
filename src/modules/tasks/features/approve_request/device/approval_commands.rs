use std::collections::BTreeMap;

use agon_shared::ids::{ApprovalId, RunId, WorkflowId, WorkspaceId};
use agon_shared::policies::ApprovalPolicy;
use chrono::Utc;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::approval_description::describe_approval_action;
use super::approval_logging::log_left_out_approval;
use crate::agents::{
    Skill, SkillChangeView, describe_skill_change, fingerprint_shown_approval,
};
use crate::devices::{Node, NodeError, encode_reply};
use crate::tasks::shared::{
    ApprovalAction, ApprovalDecision, ApprovalRequest,
    ChangeWorkspaceApprovalPolicyRequest, CreateApprovalRequest,
    DecideApprovalRequest, open_approval, seal_action, sign_decision,
};
use crate::workspaces::WorkspaceKeyring;

pub const APPROVAL_COMMAND_NAMES: [&str; 4] = [
    "list_approvals",
    "create_approval",
    "decide_approval",
    "change_workspace_approval_policy",
];

#[derive(Debug, Deserialize)]
#[serde(tag = "command", rename_all = "snake_case", deny_unknown_fields)]
pub enum ApprovalCommand {
    ListApprovals {},
    CreateApproval {
        run_id: Option<RunId>,
        action: ApprovalAction,
    },
    DecideApproval {
        approval_id: ApprovalId,
        fingerprint: String,
        decision: ApprovalDecision,
    },
    ChangeWorkspaceApprovalPolicy {
        workspace_id: WorkspaceId,
        approval_policy: ApprovalPolicy,
    },
}

#[derive(Debug, Serialize)]
struct ApprovalView {
    approval: ApprovalRequest,
    description: String,
    fingerprint: String,
    is_waiting: bool,
    skill_change: Option<SkillChangeView>,
}

#[derive(Debug, Serialize)]
struct ApprovalsView {
    waiting_count: usize,
    approvals: Vec<ApprovalView>,
}

pub async fn handle_approval_command(
    node: &Node,
    command: ApprovalCommand,
) -> Result<Value, NodeError> {
    let session = node.open_session()?;
    let client = session.client();
    match command {
        ApprovalCommand::ListApprovals {} => {
            let approvals = client.list_approvals().await?;
            let mut workflow_names = BTreeMap::new();
            for listing in client.list_workflows().await? {
                let workflow = listing.workflow;
                workflow_names.insert(workflow.id, workflow.name);
            }
            let sealed_skills = client.list_skills().await?;
            let approvals_view = build_approvals_view(
                &session.keyring,
                approvals,
                &workflow_names,
                &sealed_skills,
            )?;
            encode_reply(&approvals_view)
        }
        ApprovalCommand::CreateApproval { run_id, action } => {
            if matches!(action, ApprovalAction::ImproveSkill { .. }) {
                return Err(NodeError::SkillProposalAsApproval);
            }
            let keyring = &session.keyring;
            let request = CreateApprovalRequest {
                id: None,
                run_id,
                action: seal_action(&keyring.list_keys(), &action)?,
            };
            let created = client.create_approval(&request).await?;
            encode_reply(&open_approval(keyring, &created)?)
        }
        ApprovalCommand::DecideApproval {
            approval_id,
            fingerprint,
            decision,
        } => {
            let approvals = client.list_approvals().await?;
            let approval = approvals
                .iter()
                .find(|approval| approval.id == approval_id)
                .ok_or_else(|| NodeError::NotFound {
                    kind: "approval",
                    identifier: approval_id.0.to_string(),
                })?;
            let is_improvement =
                matches!(approval.action, ApprovalAction::ImproveSkill { .. });
            let sealed_skills = if is_improvement {
                client.list_skills().await?
            } else {
                Vec::new()
            };
            let listed_fingerprint =
                fingerprint_shown_approval(approval, &sealed_skills)?;
            if listed_fingerprint != fingerprint {
                return Err(NodeError::ChangedApproval);
            }
            let signed_decision = sign_decision(
                &session.identity,
                approval,
                decision,
                Utc::now(),
            );
            let request = DecideApprovalRequest {
                decision: signed_decision?,
            };
            client.decide_approval(approval_id, &request).await?;
            Ok(Value::Null)
        }
        ApprovalCommand::ChangeWorkspaceApprovalPolicy {
            workspace_id,
            approval_policy,
        } => {
            let request =
                ChangeWorkspaceApprovalPolicyRequest { approval_policy };
            let workspace = client
                .change_workspace_approval_policy(workspace_id, &request)
                .await?;
            encode_reply(&workspace)
        }
    }
}

fn build_approvals_view(
    keyring: &WorkspaceKeyring,
    approvals: Vec<ApprovalRequest>,
    workflow_names: &BTreeMap<WorkflowId, String>,
    sealed_skills: &[Skill],
) -> Result<ApprovalsView, NodeError> {
    let mut approval_views = Vec::new();
    for approval in approvals {
        let approval_view = build_approval_view(
            keyring,
            &approval,
            workflow_names,
            sealed_skills,
        );
        match approval_view {
            Ok(approval_view) => approval_views.push(approval_view),
            Err(NodeError::UnreadableSealedText(_)) => {
                log_left_out_approval(approval.id);
            }
            Err(problem) => return Err(problem),
        }
    }
    let waiting_count = approval_views
        .iter()
        .filter(|approval_view| approval_view.is_waiting)
        .count();
    Ok(ApprovalsView {
        waiting_count,
        approvals: approval_views,
    })
}

fn build_approval_view(
    keyring: &WorkspaceKeyring,
    approval: &ApprovalRequest,
    workflow_names: &BTreeMap<WorkflowId, String>,
    sealed_skills: &[Skill],
) -> Result<ApprovalView, NodeError> {
    let opened_approval = open_approval(keyring, approval)?;
    let description =
        describe_approval_action(&opened_approval.action, workflow_names);
    let skill_change = describe_skill_change(
        keyring,
        &opened_approval.action,
        sealed_skills,
    )?;
    Ok(ApprovalView {
        fingerprint: fingerprint_shown_approval(approval, sealed_skills)?,
        is_waiting: approval.is_waiting(),
        approval: opened_approval,
        description,
        skill_change,
    })
}
