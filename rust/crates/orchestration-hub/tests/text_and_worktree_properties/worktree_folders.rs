use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use orchestration_core::identifiers::TaskId;
use orchestration_hub::clone_locks::CloneLocks;
use orchestration_hub::held_work::{HeldWork, TaskBranch, list_held_work};
use orchestration_hub::leftover_removal::remove_forgotten_tasks;
use orchestration_hub::worktree_plan::{WorktreeLifetime, WorktreePlan};
use orchestration_hub::worktree_roots::WorktreeRoots;
use orchestration_hub::worktrees::{
    PreparedWorkspace, WorktreeError, create_worktrees,
};
use proptest::prelude::*;

use crate::git_support::{
    RunnerFolders, create_origin, numbered_task_id, plan_for, run_git,
};
use crate::hub_files_and_terminal_properties::held_folders::{
    create_held_folders, to_case_error,
};
use crate::worktree_support::{any_hostile_title, any_lifetime};

pub type CaseResult<T> = Result<T, TestCaseError>;

pub const GIT_CASES: u32 = 4;
pub const WORK_FILE_NAME: &str = "work.txt";
pub const REPOSITORY_NAMES: [&str; 3] = ["app", "api", "docs"];

#[derive(Clone, Debug)]
pub struct TaskShape {
    pub title: String,
    pub lifetime: WorktreeLifetime,
    pub repository_count: usize,
}

pub struct PreparedTask {
    pub folders: RunnerFolders,
    pub origins: Vec<PathBuf>,
    pub plan: WorktreePlan,
}

impl PreparedTask {
    pub fn first_worktree(&self) -> &Path {
        &self.plan.repositories[0].worktree
    }

    pub fn plan_sibling(
        &self,
        task_number: u128,
        title: &str,
        lifetime: WorktreeLifetime,
    ) -> CaseResult<WorktreePlan> {
        plan_task(&self.folders, task_number, title, lifetime, &self.origins)
    }
}

pub fn any_task_shape() -> impl Strategy<Value = TaskShape> {
    let repository_count = 1..=REPOSITORY_NAMES.len();
    (any_hostile_title(), any_lifetime(), repository_count).prop_map(
        |(title, lifetime, repository_count)| TaskShape {
            title,
            lifetime,
            repository_count,
        },
    )
}

pub fn prepare_folders() -> CaseResult<RunnerFolders> {
    let held = create_held_folders().map_err(to_case_error)?;
    Ok(RunnerFolders {
        temporary: held.temporary,
        cache_root: held.roots.cache_root,
        worktrees_root: held.roots.worktrees_root,
    })
}

pub fn create_origins(
    folders: &RunnerFolders,
    count: usize,
) -> CaseResult<Vec<PathBuf>> {
    let mut origins = Vec::new();
    for name in REPOSITORY_NAMES.iter().take(count) {
        origins.push(create_origin(folders, name).map_err(to_case_error)?);
    }
    Ok(origins)
}

pub fn plan_task(
    folders: &RunnerFolders,
    task_number: u128,
    title: &str,
    lifetime: WorktreeLifetime,
    origins: &[PathBuf],
) -> CaseResult<WorktreePlan> {
    let task_id = numbered_task_id(task_number).map_err(to_case_error)?;
    plan_for(folders, task_id, title, lifetime, origins).map_err(to_case_error)
}

pub fn plan_new_task(
    task_number: u128,
    title: &str,
    lifetime: WorktreeLifetime,
    repository_count: usize,
) -> CaseResult<PreparedTask> {
    let folders = prepare_folders()?;
    let origins = create_origins(&folders, repository_count)?;
    let plan = plan_task(&folders, task_number, title, lifetime, &origins)?;
    Ok(PreparedTask {
        folders,
        origins,
        plan,
    })
}

pub fn create_new_task(
    task_number: u128,
    title: &str,
    lifetime: WorktreeLifetime,
    repository_count: usize,
) -> CaseResult<PreparedTask> {
    let task = plan_new_task(task_number, title, lifetime, repository_count)?;
    create(&task.plan)?;
    Ok(task)
}

pub fn plan_shaped_task(
    task_number: u128,
    shape: &TaskShape,
) -> CaseResult<PreparedTask> {
    let repository_count = shape.repository_count;
    plan_new_task(task_number, &shape.title, shape.lifetime, repository_count)
}

pub fn create_shaped_task(
    task_number: u128,
    shape: &TaskShape,
) -> CaseResult<PreparedTask> {
    let task = plan_shaped_task(task_number, shape)?;
    create(&task.plan)?;
    Ok(task)
}

pub fn create(plan: &WorktreePlan) -> CaseResult<PreparedWorkspace> {
    create_worktrees(plan, &CloneLocks::default()).map_err(to_case_error)
}

pub fn roots_of(folders: &RunnerFolders) -> WorktreeRoots {
    WorktreeRoots {
        cache_root: folders.cache_root.clone(),
        worktrees_root: folders.worktrees_root.clone(),
    }
}

pub fn forget_task(
    folders: &RunnerFolders,
    task_number: u128,
) -> CaseResult<()> {
    let held_work =
        list_held_work(&roots_of(folders)).map_err(to_case_error)?;
    let task_id = numbered_task_id(task_number).map_err(to_case_error)?;
    let problems =
        remove_forgotten_tasks(&held_work, &BTreeSet::from([task_id]));
    prop_assert!(problems.is_empty(), "{problems:?}");
    Ok(())
}

pub fn forget_branch(
    cached_clone: &Path,
    branch: &str,
    task_id: TaskId,
) -> Vec<WorktreeError> {
    let held_work = HeldWork {
        task_branches: vec![TaskBranch {
            cached_clone: cached_clone.to_path_buf(),
            branch: branch.to_owned(),
            task_id,
        }],
        ..HeldWork::default()
    };
    remove_forgotten_tasks(&held_work, &BTreeSet::from([task_id]))
}

pub fn list_entries(folder: &Path) -> CaseResult<BTreeSet<PathBuf>> {
    let mut entries = BTreeSet::new();
    for entry in fs::read_dir(folder)? {
        entries.insert(entry?.path());
    }
    Ok(entries)
}

pub fn git(directory: &Path, arguments: &[&str]) -> CaseResult<String> {
    run_git(directory, arguments).map_err(to_case_error)
}

pub fn branch_exists(clone: &Path, branch: &str) -> CaseResult<bool> {
    let reference = format!("refs/heads/{branch}");
    let format = "--format=%(refname)";
    let listing = git(clone, &["for-each-ref", format, &reference])?;
    Ok(listing == reference)
}
