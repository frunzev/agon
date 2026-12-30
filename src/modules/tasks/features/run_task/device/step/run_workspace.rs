use std::collections::BTreeMap;
use std::path::PathBuf;
use std::pin::pin;
use std::sync::Arc;

use agon_shared::git::{CloneLocks, CloneWorktree, GIT_DIRECTORY_NAME};
use agon_shared::ids::DeviceId;
use tokio::task::spawn_blocking;

use crate::agents::{
    WorkspaceMounts, render_agents_markdown, restore_project_agents_file,
    write_agents_file,
};
use crate::projects::{
    BRANCH_FETCH_LIMIT, BranchFetchProblem, NewerCommits, NewerCommitsProblem,
    Repository, fetch_task_branch, take_newer_commits,
};
use crate::tasks::features::run_task::{
    CloneSource, KeptPatch, PreparedWorkspace, RunError, SharedWorkingSteps,
    WorktreeLocks, WorktreeOrigin, WorktreePlan, create_worktrees,
    describe_worktree_request, find_assigned_runner, is_git_checkout,
    log_task_folder_removal_failure, plan_worktree, remove_task_folder,
    take_unfinished_work,
};
use crate::tasks::shared::{RunAssignment, WorktreeRoots};

type FetchProblems = BTreeMap<PathBuf, BranchFetchProblem>;

#[derive(Debug)]
pub struct RepositoryCheckout {
    pub(crate) cached_clone: PathBuf,
    pub(crate) worktree: CloneWorktree,
    pub(crate) repository: Repository,
    pub(crate) origin: WorktreeOrigin,
    pub(crate) newer_commits: Result<NewerCommits, NewerCommitsProblem>,
}

impl RepositoryCheckout {
    pub(crate) fn folder_name(&self) -> String {
        let folder_name = self.worktree.folder.file_name().unwrap_or_default();
        folder_name.to_string_lossy().into_owned()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TaskFolderKeeping {
    KeptForTheProject,
    RemovedOnceIdle,
}

#[derive(Debug)]
pub struct RunWorkspace {
    pub(crate) branch: String,
    pub(crate) mounts: WorkspaceMounts,
    pub(crate) checkouts: Vec<RepositoryCheckout>,
    pub(crate) runner: Option<DeviceId>,
    pub(crate) kept_patches: Vec<KeptPatch>,
    pub(crate) working_steps: SharedWorkingSteps,
    pub(crate) task_folder_keeping: TaskFolderKeeping,
}

pub(crate) async fn prepare_run_workspace(
    assignment: &RunAssignment,
    worktree_roots: &WorktreeRoots,
    clone_source: &CloneSource,
    clone_locks: &Arc<CloneLocks>,
    worktree_locks: &WorktreeLocks,
    stopped: impl Future<Output = ()>,
) -> Result<RunWorkspace, RunError> {
    let request =
        describe_worktree_request(assignment, worktree_roots, clone_source);
    let plan = plan_worktree(&request)?;
    let mut fetch_problems =
        fetch_kept_branches(&plan, clone_locks, stopped).await?;

    let working_steps = worktree_locks.working_steps_for(&plan.task_folder);
    let mut steps_in_folder = working_steps.lock().await;
    let creation =
        create_worktrees_in_background(plan.clone(), Arc::clone(clone_locks));
    let prepared = creation.await?;

    let rules_markdown = render_project_rules(assignment);
    let mut checkouts = Vec::new();
    let planned_repositories = plan.repositories.iter();
    let prepared_worktrees = prepared.worktrees.iter();
    for ((planned, repository), prepared_worktree) in planned_repositories
        .zip(&request.repositories)
        .zip(prepared_worktrees)
    {
        let worktree = CloneWorktree {
            folder: planned.worktree.clone(),
            clone_git_folder: planned.cached_clone.join(GIT_DIRECTORY_NAME),
        };
        let is_kept = prepared_worktree.origin == WorktreeOrigin::Reused;
        if is_kept && steps_in_folder.is_idle() {
            restore_project_agents_file(&worktree).await?;
        }
        let newer_commits = match fetch_problems.remove(&planned.worktree) {
            Some(problem) => Err(NewerCommitsProblem::NotFetched(problem)),
            None => {
                take_newer_commits(&worktree, &plan.branch, &steps_in_folder)
                    .await
            }
        };
        write_agents_file(&worktree.folder, &rules_markdown)?;
        checkouts.push(RepositoryCheckout {
            cached_clone: planned.cached_clone.clone(),
            worktree,
            repository: repository.clone(),
            origin: prepared_worktree.origin,
            newer_commits,
        });
    }

    let kept_patches =
        take_unfinished_work(assignment, &checkouts, &steps_in_folder).await?;
    steps_in_folder.enter();
    drop(steps_in_folder);

    Ok(RunWorkspace {
        branch: plan.branch,
        mounts: prepared.mounts,
        checkouts,
        runner: find_assigned_runner(assignment),
        kept_patches,
        working_steps,
        task_folder_keeping: choose_task_folder_keeping(assignment),
    })
}

async fn fetch_kept_branches(
    plan: &WorktreePlan,
    clone_locks: &CloneLocks,
    stopped: impl Future<Output = ()>,
) -> Result<FetchProblems, RunError> {
    let mut stopped = pin!(stopped);
    let mut fetch_problems = FetchProblems::new();
    for planned in &plan.repositories {
        if !is_git_checkout(&planned.worktree) {
            continue;
        }

        let fetching = fetch_task_branch(
            &planned.cached_clone,
            &plan.branch,
            clone_locks,
            BRANCH_FETCH_LIMIT,
            stopped.as_mut(),
        );
        match fetching.await {
            Ok(()) => {}
            Err(BranchFetchProblem::Stopped) => return Err(RunError::Stopped),
            Err(problem) => {
                fetch_problems.insert(planned.worktree.clone(), problem);
            }
        }
    }
    Ok(fetch_problems)
}

pub fn remove_idle_task_folder(workspace: &RunWorkspace) {
    if workspace.task_folder_keeping == TaskFolderKeeping::KeptForTheProject {
        return;
    }
    let removal = remove_task_folder(&workspace.mounts.task_folder);
    if let Err(problem) = removal {
        log_task_folder_removal_failure(&problem);
    }
}

fn choose_task_folder_keeping(
    assignment: &RunAssignment,
) -> TaskFolderKeeping {
    if assignment.project.is_some() {
        return TaskFolderKeeping::KeptForTheProject;
    }
    TaskFolderKeeping::RemovedOnceIdle
}

fn render_project_rules(assignment: &RunAssignment) -> String {
    let Some(project) = &assignment.project else {
        return String::new();
    };
    render_agents_markdown(&assignment.rules, project.workspace_id, project.id)
}

async fn create_worktrees_in_background(
    plan: WorktreePlan,
    clone_locks: Arc<CloneLocks>,
) -> Result<PreparedWorkspace, RunError> {
    let creation =
        spawn_blocking(move || create_worktrees(&plan, &clone_locks));
    Ok(creation.await??)
}
