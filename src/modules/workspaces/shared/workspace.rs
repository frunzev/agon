use agon_shared::encryption::{
    DeviceIdentity, ItemProof, SecurityError, SignedItem, prove_item,
};
use agon_shared::ids::WorkspaceId;
use agon_shared::policies::{ApprovalPolicy, ProtectedFiles};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Workspace {
    pub id: WorkspaceId,
    pub name: String,
    pub app_server_address: String,
    #[serde(default)]
    pub approval_policy: ApprovalPolicy,
    #[serde(default)]
    pub protected_files: ProtectedFiles,
    #[serde(default)]
    pub proofs: WorkspaceProofs,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorkspaceProofs {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub approval_policy: Option<ItemProof>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub protected_files: Option<ItemProof>,
}

#[derive(Clone, Debug)]
pub struct WorkspaceApprovals {
    pub workspace_id: WorkspaceId,
    pub approval_policy: ApprovalPolicy,
    pub proof: Option<ItemProof>,
}

#[derive(Clone, Debug)]
pub struct WorkspaceProtection {
    pub workspace_id: WorkspaceId,
    pub protected_files: ProtectedFiles,
    pub proof: Option<ItemProof>,
}

impl SignedItem for WorkspaceApprovals {
    type Statement = ApprovalPolicy;

    const DOMAIN: &'static str = "orchestration-workspace-approvals-v1";

    fn id(&self) -> Uuid {
        self.workspace_id.0
    }

    fn statement(&self) -> ApprovalPolicy {
        self.approval_policy
    }

    fn proof(&self) -> Option<&ItemProof> {
        self.proof.as_ref()
    }
}

impl SignedItem for WorkspaceProtection {
    type Statement = ProtectedFiles;

    const DOMAIN: &'static str = "orchestration-workspace-protection-v1";

    fn id(&self) -> Uuid {
        self.workspace_id.0
    }

    fn statement(&self) -> ProtectedFiles {
        self.protected_files.clone()
    }

    fn proof(&self) -> Option<&ItemProof> {
        self.proof.as_ref()
    }
}

pub fn sign_first_settings(
    identity: &DeviceIdentity,
    workspace_id: WorkspaceId,
    now: DateTime<Utc>,
) -> Result<WorkspaceProofs, SecurityError> {
    let approvals = WorkspaceApprovals {
        workspace_id,
        approval_policy: ApprovalPolicy::default(),
        proof: None,
    };
    let protection = WorkspaceProtection {
        workspace_id,
        protected_files: ProtectedFiles::default(),
        proof: None,
    };
    Ok(WorkspaceProofs {
        approval_policy: Some(prove_item(identity, &approvals, now)?),
        protected_files: Some(prove_item(identity, &protection, now)?),
    })
}
