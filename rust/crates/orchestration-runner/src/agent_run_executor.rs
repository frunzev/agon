use std::sync::Arc;
use std::time::Duration;

use chrono::Utc;
use orchestration_api::work::{RunAssignment, RunEvent};
use orchestration_core::agent_place::find_sandbox_place;
use orchestration_hub::clone_locks::CloneLocks;
use orchestration_hub::clone_source::CloneSource;
use orchestration_hub::task_places::note_task_place;
use orchestration_hub::workspace_mounts::WorkspaceMounts;

use crate::agent_sandbox::AgentSandbox;
use crate::approval_notes::note_in_log;
use crate::assigned_step::run_assigned_step;
use crate::branch_pusher::BranchPusher;
use crate::cancellation_watch::wait_until_cancelled;
use crate::checkout_settling::settle_new_checkouts;
use crate::container_gate::limit_container_network;
use crate::network_removals::NetworkRemovals;
use crate::newer_commits::describe_missed_commits;
use crate::protected_mounts::hide_protected_files;
use crate::repository_access::RepositoryAccess;
use crate::run_context::RunContext;
use crate::run_error::RunError;
use crate::run_events::post_run_events;
use crate::run_executor::{RunExecutor, RunOutcome};
use crate::run_guard::{HiddenFolders, is_guarded, start_run_guard};
use crate::run_reports::report_step_failure;
use crate::run_workspace::{RunWorkspace, prepare_run_workspace};
use crate::runner_configuration::{
    ConfigurationProblem, RunnerConfiguration, WorktreeRoots,
    validate_configuration,
};
use crate::runner_server::RunnerServer;
use crate::sandbox_choice::{choose_sandbox, open_sandbox_for_step};
use crate::step_plan::{StepPlan, plan_assigned_step};
use crate::subscription_sandbox::{enter_subscription, find_wanted_place};
use crate::task_files::TaskFiles;
use crate::time_limit::start_time_limit;
use crate::unfinished_work_taking::describe_kept_patch;
use crate::worktree_departure::leave_worktree;
use crate::worktree_locks::WorktreeLocks;

#[derive(Debug)]
pub struct AgentRunExecutor<S, P> {
    server: Arc<S>,
    pusher: Arc<P>,
    sandboxes: Vec<AgentSandbox>,
    hidden_folders: HiddenFolders,
    worktree_roots: WorktreeRoots,
    clone_source: CloneSource,
    cancellation_check_interval: Duration,
    unfinished_work_save_interval: Duration,
    clone_locks: Arc<CloneLocks>,
    worktree_locks: WorktreeLocks,
    network_removals: NetworkRemovals,
}

struct PreparedRun<S, P> {
    step: StepPlan,
    context: RunContext<S, P>,
}

impl<S: RunnerServer, P: BranchPusher> AgentRunExecutor<S, P> {
    pub fn new(
        server: Arc<S>,
        pusher: P,
        configuration: &RunnerConfiguration,
    ) -> Result<Self, ConfigurationProblem> {
        validate_configuration(configuration)?;
        Ok(Self {
            server,
            pusher: Arc::new(pusher),
            sandboxes: configuration.sandboxes.clone(),
            hidden_folders: configuration.hidden_folders.clone(),
            worktree_roots: configuration.worktree_roots.clone(),
            clone_source: configuration.clone_source.clone(),
            cancellation_check_interval: configuration
                .intervals
                .cancellation_check,
            unfinished_work_save_interval: configuration
                .intervals
                .unfinished_work_save,
            clone_locks: Arc::new(CloneLocks::default()),
            worktree_locks: WorktreeLocks::default(),
            network_removals: NetworkRemovals::default(),
        })
    }

    pub(crate) fn network_removals(&self) -> NetworkRemovals {
        self.network_removals.clone()
    }

    async fn prepare_run(
        &self,
        assignment: &RunAssignment,
    ) -> Result<PreparedRun<S, P>, RunError> {
        let step = plan_assigned_step(assignment)?;
        let wanted_place =
            find_wanted_place(assignment.task.agent_place, &step.choice);
        let offered_sandbox = choose_sandbox(&self.sandboxes, wanted_place)
            .ok_or(RunError::PlaceNotOffered)?;
        let sandbox = enter_subscription(
            open_sandbox_for_step(offered_sandbox, &step.limits),
            &step.choice,
            &self.hidden_folders.runner_data,
        )?;
        let repository_access = RepositoryAccess::of_assignment(assignment);
        if let Some(project) = &assignment.project {
            for repository in &project.repositories {
                repository_access
                    .require(self.server.as_ref(), &repository.address)
                    .await?;
            }
        }
        let guard = start_run_guard(
            &sandbox,
            &self.hidden_folders,
            &assignment.protected_files,
        )
        .await
        .map_err(RunError::NetworkNotLimited)?;
        let runner_data = &self.hidden_folders.runner_data;
        let removals = &self.network_removals;
        let (sandbox, container_gate) =
            limit_container_network(sandbox, runner_data, removals).await?;
        let step_in_work = assignment.step_in_work();
        let stopped = wait_until_cancelled(
            self.server.as_ref(),
            &step_in_work,
            self.cancellation_check_interval,
        );
        let prepared_workspace = prepare_run_workspace(
            assignment,
            &self.worktree_roots,
            &self.clone_source,
            &self.clone_locks,
            &self.worktree_locks,
            stopped,
        )
        .await?;
        let finishing = self
            .finish_workspace_preparation(
                assignment,
                &sandbox,
                &prepared_workspace,
            )
            .await;
        let hidden_mounts = match finishing {
            Ok(hidden_mounts) => hidden_mounts,
            Err(problem) => {
                leave_worktree(&prepared_workspace).await;
                return Err(problem);
            }
        };
        let workspace = RunWorkspace {
            mounts: hidden_mounts,
            ..prepared_workspace
        };

        let task_files = TaskFiles::of_workspace(&sandbox, &workspace);
        let context = RunContext {
            server: Arc::clone(&self.server),
            pusher: Arc::clone(&self.pusher),
            run_id: assignment.run.id,
            step_in_work,
            repository_access,
            sandbox,
            time_limit: start_time_limit(&step.limits),
            guard,
            _container_gate: container_gate,
            workspace,
            task_files: Arc::new(task_files),
            protected_files: assignment.protected_files.clone(),
            cancellation_check_interval: self.cancellation_check_interval,
            unfinished_work_save_interval: self.unfinished_work_save_interval,
            saved_unfinished_work: assignment.unfinished_work.clone(),
        };
        Ok(PreparedRun { step, context })
    }

    async fn finish_workspace_preparation(
        &self,
        assignment: &RunAssignment,
        sandbox: &AgentSandbox,
        workspace: &RunWorkspace,
    ) -> Result<WorkspaceMounts, RunError> {
        let place = find_sandbox_place(sandbox.kind)
            .ok_or(RunError::PlaceNotOffered)?;
        note_task_place(&workspace.mounts.task_folder, place)
            .map_err(RunError::PlaceNotNoted)?;

        let hidden_mounts = hide_protected_files(
            sandbox.kind,
            &workspace.mounts,
            &assignment.protected_files,
        )
        .await?;
        let hides_files = !assignment.protected_files.patterns.is_empty();
        if is_guarded(sandbox) && hides_files {
            settle_new_checkouts(&workspace.checkouts).await?;
        }

        let branch = &workspace.branch;
        let step_name = &assignment.step_name;
        let mut events = vec![RunEvent::WorktreeCreated {
            branch: branch.clone(),
        }];
        for checkout in &workspace.checkouts {
            if let Err(problem) = &checkout.newer_commits {
                let address = &checkout.repository.address;
                let note = describe_missed_commits(branch, address, problem);
                events.push(note_in_log(step_name, &note, Utc::now()));
            }
        }
        for kept in &workspace.kept_patches {
            let note = describe_kept_patch(kept);
            events.push(note_in_log(step_name, &note, Utc::now()));
        }
        let run_id = assignment.run.id;
        post_run_events(self.server.as_ref(), run_id, events).await?;
        Ok(hidden_mounts)
    }
}

impl<S: RunnerServer, P: BranchPusher> RunExecutor for AgentRunExecutor<S, P> {
    async fn execute(&self, assignment: RunAssignment) -> RunOutcome {
        match self.prepare_run(&assignment).await {
            Ok(prepared) => {
                let step = &prepared.step;
                let context = &prepared.context;
                run_assigned_step(context, &assignment, step).await
            }
            Err(RunError::Stopped) => RunOutcome::Cancelled,
            Err(problem) => {
                let reason = problem.to_string();
                let server = self.server.as_ref();
                let run_id = assignment.run.id;
                let step_name = &assignment.step_name;
                report_step_failure(server, run_id, step_name, &reason).await;
                RunOutcome::Failed
            }
        }
    }
}
