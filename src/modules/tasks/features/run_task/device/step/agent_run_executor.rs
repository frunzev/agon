use std::sync::Arc;
use std::time::Duration;

use agon_shared::git::CloneLocks;
use chrono::Utc;

use super::assigned_step::run_assigned_step;
use super::repository_access::RepositoryAccess;
use super::run_context::RunContext;
use super::run_workspace::{RunWorkspace, prepare_run_workspace};
use super::step_plan::{StepPlan, plan_assigned_step};
use super::time_limit::start_time_limit;
use crate::agents::{
    AgentSandbox, HiddenFolders, MachineRemovals, SandboxMachine,
    choose_sandbox, enter_subscription, find_sandbox_place, is_guarded,
    open_sandbox, open_sandbox_for_step, start_run_guard,
};
use crate::projects::{BranchPusher, describe_missed_commits, note_in_log};
use crate::tasks::features::run_task::{
    CloneSource, ConfigurationProblem, RescuedMachine, RunError, RunExecutor,
    RunOutcome, RunnerConfiguration, RunnerServer, SandboxProject, TaskFiles,
    WorktreeLocks, describe_kept_patch, leave_worktree, report_step_failure,
    send_run_events, settle_new_checkouts, validate_configuration,
    wait_until_cancelled,
};
use crate::tasks::shared::{
    RunAssignment, RunEvent, WorktreeRoots, note_task_place,
};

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
    machine_removals: MachineRemovals,
}

struct OpenPlace {
    sandbox: AgentSandbox,
    machine: Option<SandboxMachine>,
    sandbox_project: Option<Arc<SandboxProject>>,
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
            machine_removals: MachineRemovals::default(),
        })
    }

    pub(crate) fn machine_removals(&self) -> MachineRemovals {
        self.machine_removals.clone()
    }

    async fn prepare_run(
        &self,
        assignment: &RunAssignment,
    ) -> Result<PreparedRun<S, P>, RunError> {
        let step = plan_assigned_step(assignment)?;
        let wanted_place = assignment.task.agent_place;
        let offered_sandbox = choose_sandbox(&self.sandboxes, wanted_place)
            .ok_or(RunError::PlaceNotOffered)?;
        self.machine_removals.wait_until_done().await;
        let sandbox = enter_subscription(
            open_sandbox_for_step(offered_sandbox, &step.limits),
            &step.choice,
            &self.hidden_folders.runner_data,
        )
        .await?;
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
        let step_in_work = assignment.step_in_work();
        let stopped = wait_until_cancelled(
            self.server.as_ref(),
            &step_in_work,
            self.cancellation_check_interval,
        );
        let workspace = prepare_run_workspace(
            assignment,
            &self.worktree_roots,
            &self.clone_source,
            &self.clone_locks,
            &self.worktree_locks,
            stopped,
        )
        .await?;
        let finishing = self
            .finish_workspace_preparation(assignment, &sandbox, &workspace)
            .await;
        let opening = match finishing {
            Ok(()) => self.open_place(assignment, sandbox, &workspace).await,
            Err(problem) => Err(problem),
        };
        let OpenPlace {
            sandbox,
            machine,
            sandbox_project,
        } = match opening {
            Ok(open_place) => open_place,
            Err(problem) => {
                leave_worktree(&workspace).await;
                return Err(problem);
            }
        };

        let project = sandbox_project.clone();
        let task_files =
            TaskFiles::of_workspace(&sandbox, &workspace, project);
        let context = RunContext {
            server: Arc::clone(&self.server),
            pusher: Arc::clone(&self.pusher),
            run_id: assignment.run.id,
            step_in_work,
            repository_access,
            sandbox,
            time_limit: start_time_limit(&step.limits),
            guard,
            _machine: RescuedMachine {
                machine,
                project: sandbox_project.clone(),
                removals: self.machine_removals(),
            },
            sandbox_project,
            workspace,
            task_files: Arc::new(task_files),
            protected_files: assignment.protected_files.clone(),
            cancellation_check_interval: self.cancellation_check_interval,
            unfinished_work_save_interval: self.unfinished_work_save_interval,
            saved_unfinished_work: assignment.unfinished_work.clone(),
        };
        Ok(PreparedRun { step, context })
    }

    async fn open_place(
        &self,
        assignment: &RunAssignment,
        sandbox: AgentSandbox,
        workspace: &RunWorkspace,
    ) -> Result<OpenPlace, RunError> {
        let task_folder = &workspace.mounts.task_folder;
        let opening =
            open_sandbox(sandbox, task_folder, &self.machine_removals);
        let (sandbox, machine) =
            opening.await.map_err(RunError::SandboxNotOpened)?;
        let protected_files = &assignment.protected_files;
        let sandbox_project =
            SandboxProject::send(&sandbox, workspace, protected_files).await?;
        Ok(OpenPlace {
            sandbox,
            machine,
            sandbox_project: sandbox_project.map(Arc::new),
        })
    }

    async fn finish_workspace_preparation(
        &self,
        assignment: &RunAssignment,
        sandbox: &AgentSandbox,
        workspace: &RunWorkspace,
    ) -> Result<(), RunError> {
        let place = find_sandbox_place(sandbox.kind)
            .ok_or(RunError::PlaceNotOffered)?;
        note_task_place(&workspace.mounts.task_folder, place)
            .map_err(RunError::PlaceNotNoted)?;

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
        send_run_events(self.server.as_ref(), run_id, events).await?;
        Ok(())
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
