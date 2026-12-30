use agon_shared::ids::{ProjectId, WorkspaceId};
use agon_shared::policies::ApprovalPolicy;
use serde::{Deserialize, Serialize};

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
}
