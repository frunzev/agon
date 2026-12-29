use std::collections::{BTreeMap, BTreeSet};

use chrono::{DateTime, Utc};
use orchestration_api::accounts::{DeviceRegistration, SealedWorkspaceKey};
use orchestration_api::updates::ChangeNotification;
use orchestration_api::work::{FollowUp, RepositoryPatch};
use orchestration_core::approval::ApprovalRequest;
use orchestration_core::device::{Device, Runner};
use orchestration_core::identifiers::{
    ApprovalId, DeviceId, ProjectId, RuleId, RunId, SkillId, TaskId,
    WorkflowId, WorkspaceId,
};
use orchestration_core::library::{Rule, Skill};
use orchestration_core::requirement_reviews::RequirementReview;
use orchestration_core::run::Run;
use orchestration_core::server_group::ServerGroup;
use orchestration_core::task::Task;
use orchestration_core::workflow::Workflow;
use orchestration_core::workspace::{Project, Workspace};
use orchestration_security::audit::AuditEntry;
use orchestration_security::identity::device_id_for;
use orchestration_security::pairing::PairingSession;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::earlier_records::read_records_with_codes;
use crate::request_ledger::CountedRequests;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct StoredState {
    pub devices: BTreeMap<DeviceId, Device>,
    pub workspace_keys: BTreeMap<DeviceId, Vec<SealedWorkspaceKey>>,
    pub workspaces: BTreeMap<WorkspaceId, Workspace>,
    #[serde(deserialize_with = "read_records_with_codes")]
    pub pairing_sessions: BTreeMap<String, PairingRecord>,
    #[serde(deserialize_with = "read_records_with_codes")]
    pub joins: BTreeMap<Uuid, JoinRecord>,
    pub projects: BTreeMap<ProjectId, Project>,
    pub workflows: BTreeMap<WorkflowId, WorkflowRecord>,
    pub skills: BTreeMap<SkillId, Skill>,
    pub rules: BTreeMap<RuleId, Rule>,
    pub tasks: BTreeMap<TaskId, Task>,
    pub runs: BTreeMap<RunId, RunRecord>,
    pub runners: BTreeMap<DeviceId, Runner>,
    pub approvals: BTreeMap<ApprovalId, ApprovalRequest>,
    pub job_marks: BTreeMap<TaskId, DateTime<Utc>>,
    pub audit_log: Vec<AuditEntry>,
    pub notifications: Vec<ChangeNotification>,
    pub latest_sequence: u64,
    #[serde(default)]
    pub server_group: ServerGroup,
    #[serde(default)]
    pub revision: u64,
    #[serde(default)]
    pub requirement_reviews: BTreeMap<ProjectId, Vec<RequirementReview>>,
    #[serde(default)]
    pub offline_devices: BTreeSet<DeviceId>,
    #[serde(default)]
    pub requested_backups: BTreeSet<DeviceId>,
    #[serde(default)]
    pub removed_keepers: BTreeMap<DeviceId, DateTime<Utc>>,
    #[serde(default)]
    pub counted_requests: CountedRequests,
    #[serde(default)]
    pub deleted_tasks: BTreeSet<TaskId>,
    #[serde(default)]
    pub deleted_repositories: BTreeSet<String>,
    #[serde(default)]
    pub workspaces_needing_new_key: BTreeSet<WorkspaceId>,
    #[serde(default)]
    pub unread_new_keys: BTreeSet<DeviceId>,
    #[serde(default = "count_every_entry")]
    pub plain_log_entries: usize,
}

const fn count_every_entry() -> usize {
    usize::MAX
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PairingRecord {
    pub session: PairingSession,
    pub started_by: DeviceId,
    pub join_id: Option<Uuid>,
    #[serde(default)]
    pub approver_commitment: Option<Vec<u8>>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct JoinRecord {
    pub session: PairingSession,
    pub started_by: DeviceId,
    pub registration: DeviceRegistration,
    #[serde(default)]
    pub joiner_nonce: Option<Vec<u8>>,
    #[serde(default)]
    pub approver_nonce: Option<Vec<u8>>,
    pub outcome: JoinOutcome,
}

impl JoinRecord {
    #[must_use]
    pub fn device_id(&self) -> DeviceId {
        device_id_for(&self.registration.signing_public_key)
    }

    #[must_use]
    pub fn is_approved(&self) -> bool {
        matches!(self.outcome, JoinOutcome::Approved { .. })
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum JoinOutcome {
    Waiting,
    Approved {
        device_id: DeviceId,
        #[serde(default)]
        introduction: Vec<u8>,
        #[serde(default)]
        approval_signature: Vec<u8>,
    },
    Rejected,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct WorkflowRecord {
    pub current: Workflow,
    pub last_signed: Option<Workflow>,
    #[serde(default)]
    pub signed_at: Option<DateTime<Utc>>,
    #[serde(default)]
    pub changed_at: Option<DateTime<Utc>>,
    #[serde(default)]
    pub changed_by: Option<DeviceId>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RunRecord {
    pub run: Run,
    pub pinned_steps: BTreeMap<String, DeviceId>,
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub lost_runners: BTreeSet<DeviceId>,
    #[serde(default)]
    pub follow_ups: BTreeMap<String, FollowUp>,
    #[serde(default)]
    pub step_sessions: BTreeMap<String, StepSession>,
    #[serde(default)]
    pub started_workflow: Option<Workflow>,
    #[serde(default)]
    pub unfinished_work: BTreeMap<String, Vec<RepositoryPatch>>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub run_tokens: BTreeMap<String, StoredRunToken>,
    #[serde(default)]
    pub received_batches: Vec<Uuid>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct StoredRunToken {
    pub digest: String,
    pub repositories: Vec<String>,
    #[serde(default)]
    pub claimed_at: DateTime<Utc>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct StepSession {
    pub session: String,
    pub runner_id: DeviceId,
    pub heard_user_messages: usize,
}
