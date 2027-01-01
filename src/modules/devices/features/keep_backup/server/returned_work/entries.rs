#[cfg(feature = "device")]
use std::mem::take;

use agon_shared::ids::{DeviceId, ProjectId, TaskId};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::agents::{Rule, Skill};
use crate::devices::shared::{RunRecord, WorkflowRecord};
use crate::projects::{Project, RequirementReview};
use crate::tasks::{ApprovalRequest, Task};
use crate::workspaces::{ReturnedAccess, Workspace};

#[cfg(feature = "device")]
const LARGEST_BATCH_BYTES: usize = 4 * 1024 * 1024;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", content = "entry", rename_all = "snake_case")]
pub enum ReturnedEntry {
    Workspace(Box<Workspace>),
    Access(Box<ReturnedAccess>),
    Project(Box<Project>),
    Skill(Box<Skill>),
    Rule(Box<Rule>),
    Workflow(Box<WorkflowRecord>),
    Task(Box<Task>),
    Run(Box<RunRecord>),
    Approval(Box<ApprovalRequest>),
    JobMark {
        task_id: TaskId,
        marked_at: DateTime<Utc>,
    },
    Reviews {
        project_id: ProjectId,
        reviews: Vec<RequirementReview>,
    },
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ReturnWorkRequest {
    pub left_term: u64,
    pub entries: Vec<ReturnedEntry>,
    pub left_behind: usize,
    pub is_last: bool,
}

#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize,
)]
pub struct ReturnWorkAnswer {
    pub accepted: usize,
    pub refused: usize,
}

impl ReturnedEntry {
    pub(super) fn list_signers(&self) -> Vec<&DeviceId> {
        let proofs = match self {
            Self::Workspace(workspace) => vec![
                workspace.proofs.approval_policy.as_ref(),
                workspace.proofs.protected_files.as_ref(),
            ],
            Self::Project(project) => vec![project.proof.as_ref()],
            Self::Skill(skill) => {
                vec![skill.proof.as_ref(), skill.instructions_proof.as_ref()]
            }
            Self::Rule(rule) => vec![rule.proof.as_ref()],
            Self::Task(task) => vec![task.proof.as_ref()],
            Self::Workflow(record) => {
                let signature = record.current.signature.as_ref();
                return signature
                    .map(|signature| &signature.signed_by)
                    .into_iter()
                    .collect();
            }
            Self::Approval(approval) => {
                let decision = approval.decision.as_ref();
                return decision
                    .map(|decision| &decision.decided_by)
                    .into_iter()
                    .collect();
            }
            Self::Access(_)
            | Self::Run(_)
            | Self::JobMark { .. }
            | Self::Reviews { .. } => Vec::new(),
        };
        proofs
            .into_iter()
            .flatten()
            .map(|proof| &proof.signed_by)
            .collect()
    }
}

#[cfg(feature = "device")]
#[must_use]
pub fn split_into_batches(
    entries: Vec<ReturnedEntry>,
) -> Vec<Vec<ReturnedEntry>> {
    let mut batches = Vec::new();
    let mut batch = Vec::new();
    let mut batch_bytes = 0_usize;
    for entry in entries {
        let entry_bytes =
            serde_json::to_vec(&entry).map_or(0, |encoded| encoded.len());
        let is_full =
            batch_bytes.saturating_add(entry_bytes) > LARGEST_BATCH_BYTES;
        if is_full && !batch.is_empty() {
            batches.push(take(&mut batch));
            batch_bytes = 0;
        }
        batch.push(entry);
        batch_bytes = batch_bytes.saturating_add(entry_bytes);
    }
    batches.push(batch);
    batches
}
