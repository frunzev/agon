use std::sync::Arc;
use std::time::Duration;

use agon_shared::ids::RunId;
use agon_shared::policies::ProtectedFiles;

use super::repository_access::RepositoryAccess;
use super::run_workspace::RunWorkspace;
use super::time_limit::TimeLimit;
use crate::agents::{AgentSandbox, RunGuard, SandboxMachine};
use crate::tasks::features::run_task::{SandboxProject, TaskFiles};
use crate::tasks::shared::{RepositoryPatch, StepInWork};

#[derive(Debug)]
pub struct RunContext<S, P> {
    pub(crate) server: Arc<S>,
    pub(crate) pusher: Arc<P>,
    pub(crate) run_id: RunId,
    pub(crate) step_in_work: StepInWork,
    pub(crate) repository_access: RepositoryAccess,
    pub(crate) sandbox: AgentSandbox,
    pub(crate) time_limit: Option<TimeLimit>,
    pub(crate) guard: Option<RunGuard>,
    pub(crate) _machine: Option<SandboxMachine>,
    pub(crate) sandbox_project: Option<Arc<SandboxProject>>,
    pub(crate) workspace: RunWorkspace,
    pub(crate) task_files: Arc<TaskFiles>,
    pub(crate) protected_files: ProtectedFiles,
    pub(crate) cancellation_check_interval: Duration,
    pub(crate) unfinished_work_save_interval: Duration,
    pub(crate) saved_unfinished_work: Vec<RepositoryPatch>,
}
