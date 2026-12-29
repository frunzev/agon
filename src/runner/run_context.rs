use std::sync::Arc;
use std::time::Duration;

use orchestration_api::work::{RepositoryPatch, StepInWork};
use orchestration_core::identifiers::RunId;
use orchestration_core::protected_files::ProtectedFiles;

use crate::agent_sandbox::AgentSandbox;
use crate::container_gate::ContainerGate;
use crate::repository_access::RepositoryAccess;
use crate::run_guard::RunGuard;
use crate::run_workspace::RunWorkspace;
use crate::task_files::TaskFiles;
use crate::time_limit::TimeLimit;

pub(crate) struct RunContext<S, P> {
    pub(crate) server: Arc<S>,
    pub(crate) pusher: Arc<P>,
    pub(crate) run_id: RunId,
    pub(crate) step_in_work: StepInWork,
    pub(crate) repository_access: RepositoryAccess,
    pub(crate) sandbox: AgentSandbox,
    pub(crate) time_limit: Option<TimeLimit>,
    pub(crate) guard: Option<RunGuard>,
    pub(crate) _container_gate: Option<ContainerGate>,
    pub(crate) workspace: RunWorkspace,
    pub(crate) task_files: Arc<TaskFiles>,
    pub(crate) protected_files: ProtectedFiles,
    pub(crate) cancellation_check_interval: Duration,
    pub(crate) unfinished_work_save_interval: Duration,
    pub(crate) saved_unfinished_work: Vec<RepositoryPatch>,
}
