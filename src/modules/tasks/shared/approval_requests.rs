use agon_shared::policies::ApprovalPolicy;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChangeWorkspaceApprovalPolicyRequest {
    pub approval_policy: ApprovalPolicy,
}
