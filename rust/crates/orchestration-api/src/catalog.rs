use chrono::{DateTime, Utc};
use orchestration_core::approval::ApprovalPolicy;
use orchestration_core::identifiers::{DeviceId, RunId};
use orchestration_core::library::{Rule, Skill};
use orchestration_core::protected_files::ProtectedFiles;
use orchestration_core::requirement_reviews::RequirementReviewChoice;
use orchestration_core::workflow::{Workflow, WorkflowSignature};
use orchestration_core::workspace::{Project, Repository};
use serde::{Deserialize, Serialize};

use crate::accounts::SealedWorkspaceKey;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CreateWorkspaceRequest {
    pub name: String,
    pub sealed_workspace_key: SealedWorkspaceKey,
    #[serde(default)]
    pub shared_skills: Vec<Skill>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RenameWorkspaceRequest {
    pub name: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChangeWorkspaceApprovalPolicyRequest {
    pub approval_policy: ApprovalPolicy,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AddWorkspaceDeviceRequest {
    pub device_id: DeviceId,
    pub sealed_workspace_key: SealedWorkspaceKey,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChangeWorkspaceKeyRequest {
    pub expected_generation: u64,
    pub new_keys: Vec<AddWorkspaceDeviceRequest>,
    pub left_out: Vec<DeviceId>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SetProtectedFilesRequest {
    pub protected_files: ProtectedFiles,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SetRequirementReviewRequest {
    pub choice: RequirementReviewChoice,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SaveProjectRequest {
    pub project: Project,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AddRepositoryRequest {
    pub repository: Repository,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RemoveRepositoryRequest {
    pub address: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct WorkflowListing {
    pub workflow: Workflow,
    pub signed_at: Option<DateTime<Utc>>,
    pub changed_at: Option<DateTime<Utc>>,
    pub changed_by: Option<DeviceId>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SaveWorkflowRequest {
    pub workflow: Workflow,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SignWorkflowRequest {
    pub signature: WorkflowSignature,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SaveSkillRequest {
    pub skill: Skill,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ImproveSkillRequest {
    pub run_id: RunId,
    pub summary: String,
    pub instructions: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SaveRuleRequest {
    pub rule: Rule,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SetRuleEnabledRequest {
    pub enabled: bool,
}
