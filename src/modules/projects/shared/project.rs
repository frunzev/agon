use agon_shared::encryption::{ItemProof, SignedItem};
use agon_shared::ids::{ProjectId, WorkspaceId};
use agon_shared::policies::ApprovalPolicy;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AgentAccess {
    ReadOnly,
    PushAfterApproval,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Repository {
    pub address: String,
    pub default_branch: String,
    pub agent_access: AgentAccess,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Project {
    pub id: ProjectId,
    pub workspace_id: WorkspaceId,
    pub name: String,
    pub repositories: Vec<Repository>,
    #[serde(default)]
    pub approval_policy: Option<ApprovalPolicy>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub proof: Option<ItemProof>,
}

impl SignedItem for Project {
    type Statement = Self;

    const DOMAIN: &'static str = "orchestration-project-v1";

    fn id(&self) -> Uuid {
        self.id.0
    }

    fn statement(&self) -> Self {
        Self {
            proof: None,
            ..self.clone()
        }
    }

    fn proof(&self) -> Option<&ItemProof> {
        self.proof.as_ref()
    }
}
