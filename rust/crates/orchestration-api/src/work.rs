use chrono::{DateTime, Utc};
use orchestration_core::agent_place::AgentPlace;
use orchestration_core::approval::{
    ApprovalAction, ApprovalPolicy, SignedDecision,
};
use orchestration_core::device::{Runner, RunnerLink};
use orchestration_core::identifiers::{
    ApprovalId, DeviceId, RunId, TaskId, WorkspaceId,
};
use orchestration_core::library::{Rule, Skill};
use orchestration_core::protected_files::ProtectedFiles;
use orchestration_core::run::{
    AgentQuestion, ChatMessage, LogLine, Run, RunFailure, StepStatus,
};
use orchestration_core::runner_agents::RunnerAgent;
use orchestration_core::task::Task;
use orchestration_core::workflow::Workflow;
use orchestration_core::workspace::Project;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TaskStart {
    Now,
    Later,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SaveTaskRequest {
    pub task: Task,
    pub start: TaskStart,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct UpdateTaskRequest {
    pub task: Task,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SendChatMessageRequest {
    pub message: ChatMessage,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum RunEvent {
    StepStatusChanged {
        step_name: String,
        status: StepStatus,
    },
    LogAppended {
        line: LogLine,
    },
    ChatAppended {
        message: ChatMessage,
    },
    SessionStarted {
        session: String,
        #[serde(default)]
        step_name: Option<String>,
    },
    MessagesRead {
        count: usize,
        #[serde(default)]
        step_name: Option<String>,
    },
    SlashCommandsListed {
        step_name: String,
        commands: Vec<String>,
    },
    QuestionAsked {
        step_name: String,
        question: AgentQuestion,
    },
    WorktreeCreated {
        branch: String,
    },
    LinkChanged {
        link: RunnerLink,
    },
    Failed {
        failure: RunFailure,
    },
    StepResultRecorded {
        step_name: String,
        result: String,
        #[serde(default)]
        outcome: Option<String>,
    },
    UnfinishedWorkSaved {
        step_name: String,
        changes: Vec<RepositoryPatch>,
    },
    Finished,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RepositoryPatch {
    pub address: String,
    pub patch: String,
    #[serde(default)]
    pub saved_by: Option<DeviceId>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RunEventsRequest {
    #[serde(default)]
    pub batch_id: Option<Uuid>,
    pub events: Vec<RunEvent>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct HeartbeatRequest {
    pub labels: Vec<String>,
    pub slots_total: u32,
    pub slots_busy: u32,
    pub link: RunnerLink,
    pub offers: Vec<AgentPlace>,
    #[serde(default)]
    pub agents: Vec<RunnerAgent>,
    pub allowed_hosts: Vec<String>,
    #[serde(default)]
    pub cached_repositories: Vec<String>,
    #[serde(default)]
    pub held_tasks: Vec<TaskId>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ForgottenWork {
    #[serde(default)]
    pub term_number: u64,
    #[serde(default)]
    pub forgotten_tasks: Vec<TaskId>,
    #[serde(default)]
    pub unused_repositories: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct HeartbeatAnswer {
    #[serde(flatten)]
    pub runner: Runner,
    #[serde(flatten)]
    pub forgotten_work: ForgottenWork,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FollowUp {
    pub answered_user_messages: usize,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RunAssignment {
    pub step_name: String,
    pub run: Run,
    pub task: Task,
    pub workspace_id: WorkspaceId,
    #[serde(default)]
    pub workspace_approval_policy: ApprovalPolicy,
    pub project: Option<Project>,
    pub workflow: Option<Workflow>,
    pub skills: Vec<Skill>,
    pub rules: Vec<Rule>,
    #[serde(default)]
    pub follow_up: Option<FollowUp>,
    #[serde(default)]
    pub protected_files: ProtectedFiles,
    #[serde(default)]
    pub unfinished_work: Vec<RepositoryPatch>,
    #[serde(default)]
    pub run_token: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RepositoryAccessRequest {
    pub step_name: String,
    pub run_token: String,
    pub repository_address: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct StepInWork {
    pub run_id: RunId,
    pub step_name: String,
}

impl RunAssignment {
    #[must_use]
    pub fn step_in_work(&self) -> StepInWork {
        StepInWork {
            run_id: self.run.id,
            step_name: self.step_name.clone(),
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ClaimRequest {
    pub steps_in_work: Vec<StepInWork>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ClaimResponse {
    pub assignment: Option<RunAssignment>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SetAcceptingRunsRequest {
    pub accepting_new_runs: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CreateApprovalRequest {
    #[serde(default)]
    pub id: Option<ApprovalId>,
    pub run_id: Option<RunId>,
    pub action: ApprovalAction,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DecideApprovalRequest {
    pub decision: SignedDecision,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AnswerPersonStepRequest {
    pub answer: String,
    #[serde(default)]
    pub choice: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct OpenPersonStep {
    pub run_id: RunId,
    pub task_id: TaskId,
    pub workspace_id: WorkspaceId,
    pub step_name: String,
    pub question: String,
    pub choices: Vec<String>,
    pub asked_at: Option<DateTime<Utc>>,
    #[serde(default)]
    pub is_agent_question: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TaskSaved {
    pub task: Task,
    pub run: Option<Run>,
}
