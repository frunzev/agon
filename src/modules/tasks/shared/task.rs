use agon_shared::encryption::{ItemProof, SignedItem};
use agon_shared::ids::{
    DeviceId, ProjectId, SkillId, TaskId, WorkflowId, WorkspaceId,
};
use agon_shared::policies::ApprovalPolicy;
use chrono::{DateTime, Utc, Weekday};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::runner_types::RunnerTarget;
use crate::agents::{AgentChoice, AgentPlace};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum TaskDoer {
    OneAgent(AgentChoice),
    Workflow { workflow_id: WorkflowId },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TimeOfDay {
    pub hour: u32,
    pub minute: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ClockChange {
    pub at: DateTime<Utc>,
    pub shift_minutes: i32,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "every", rename_all = "snake_case")]
pub enum Schedule {
    Hour {
        minute: u32,
    },
    Day {
        at: TimeOfDay,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        clock_changes: Vec<ClockChange>,
    },
    Week {
        on: Weekday,
        at: TimeOfDay,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        clock_changes: Vec<ClockChange>,
    },
}

impl Schedule {
    #[must_use]
    pub const fn every_day(at: TimeOfDay) -> Self {
        Self::Day {
            at,
            clock_changes: Vec::new(),
        }
    }

    #[must_use]
    pub const fn every_week(on: Weekday, at: TimeOfDay) -> Self {
        Self::Week {
            on,
            at,
            clock_changes: Vec::new(),
        }
    }

    #[must_use]
    pub fn with_clock_changes(mut self, changes: Vec<ClockChange>) -> Self {
        match &mut self {
            Self::Hour { .. } => {}
            Self::Day { clock_changes, .. }
            | Self::Week { clock_changes, .. } => *clock_changes = changes,
        }
        self
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TaskStatus {
    ToDo,
    Running,
    WaitingForApproval,
    Failed,
    Done,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum TaskPlace {
    InProject { project_id: ProjectId },
    InWorkspace { workspace_id: WorkspaceId },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Task {
    pub id: TaskId,
    pub title: String,
    pub details: String,
    #[serde(flatten)]
    pub place: TaskPlace,
    pub doer: TaskDoer,
    pub runs_on: RunnerTarget,
    #[serde(default = "place_of_tasks_saved_before_places")]
    pub agent_place: Option<AgentPlace>,
    pub skills: Vec<SkillId>,
    pub uses_automatic_skills: bool,
    #[serde(default)]
    pub approval_policy: Option<ApprovalPolicy>,
    pub schedule: Option<Schedule>,
    pub status: TaskStatus,
    pub created_at: DateTime<Utc>,
    #[serde(default)]
    pub saved_by: Option<DeviceId>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub proof: Option<ItemProof>,
}

const PLACE_OF_TASKS_SAVED_BEFORE_PLACES: Option<AgentPlace> =
    Some(AgentPlace::Container);

const fn place_of_tasks_saved_before_places() -> Option<AgentPlace> {
    PLACE_OF_TASKS_SAVED_BEFORE_PLACES
}

impl SignedItem for Task {
    type Statement = Self;

    const DOMAIN: &'static str = "orchestration-task-v1";

    fn id(&self) -> Uuid {
        self.id.0
    }

    fn statement(&self) -> Self {
        Self {
            status: TaskStatus::ToDo,
            created_at: DateTime::UNIX_EPOCH,
            saved_by: None,
            proof: None,
            ..self.clone()
        }
    }

    fn proof(&self) -> Option<&ItemProof> {
        self.proof.as_ref()
    }
}
