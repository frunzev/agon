use std::fs;
use std::path::{Path, PathBuf};

use orchestration_hub::cached_clones::list_cached_repositories;
use orchestration_hub::clone_locks::CloneLocks;
use orchestration_hub::held_work::list_held_work;
use orchestration_hub::leftover_removal::{
    remove_forgotten_tasks, remove_unused_clones,
};
use orchestration_hub::worktree_plan::{WorktreeLifetime, WorktreePlan};
use orchestration_hub::worktree_roots::WorktreeRoots;
use orchestration_hub::worktrees::create_worktrees;
use proptest::prelude::*;

use crate::git_support::{
    RunnerFolders, create_origin, numbered_task_id, plan_for, run_git,
};
use crate::process_and_cover_properties::target_folders::{
    create_target_folder, fail_with,
};
use crate::text_and_worktree_properties::worktree_folders::roots_of;

const ORIGIN_NAMES: [&str; 2] = ["app", "site"];
pub const UNCOMMITTED_FILE: &str = "notes.txt";
const CACHE_FOLDER_NAME: &str = "cache";
const WORKTREES_FOLDER_NAME: &str = "worktrees";
const FIRST_TASK_NUMBER: u128 = 0x7100;

pub struct PlannedTask {
    pub plan: WorktreePlan,
}

pub struct Leftovers {
    pub folders: RunnerFolders,
    pub planned_tasks: Vec<PlannedTask>,
    pub roots: WorktreeRoots,
}

pub fn create_leftovers(
    task_count: usize,
) -> Result<Leftovers, TestCaseError> {
    let folders = prepare_target_runner_folders()?;
    let origins = create_origins(&folders)?;
    let planned_tasks = create_tasks(&folders, &origins, task_count)?;
    let roots = roots_of(&folders);
    Ok(Leftovers {
        folders,
        planned_tasks,
        roots,
    })
}

pub fn forget_tasks_and_first_clone(
    roots: &WorktreeRoots,
) -> Result<Vec<String>, TestCaseError> {
    let addresses = list_addresses(&roots.cache_root)?;
    let held_work =
        list_held_work(roots).map_err(|problem| fail_with(&problem))?;
    let deleted_tasks = held_work.list_task_ids();
    let mut problems = remove_forgotten_tasks(&held_work, &deleted_tasks);
    problems.extend(remove_unused_clones(roots, &addresses[..1]));
    prop_assert!(problems.is_empty(), "{problems:?}");
    Ok(addresses)
}

fn prepare_target_runner_folders() -> Result<RunnerFolders, TestCaseError> {
    let temporary = create_target_folder()?;
    Ok(RunnerFolders {
        cache_root: temporary.path().join(CACHE_FOLDER_NAME),
        worktrees_root: temporary.path().join(WORKTREES_FOLDER_NAME),
        temporary,
    })
}

fn create_origins(
    folders: &RunnerFolders,
) -> Result<Vec<PathBuf>, TestCaseError> {
    let mut origins = Vec::new();
    for name in ORIGIN_NAMES {
        origins.push(
            create_origin(folders, name)
                .map_err(|problem| fail_with(&problem))?,
        );
    }
    Ok(origins)
}

fn create_tasks(
    folders: &RunnerFolders,
    origins: &[PathBuf],
    task_count: usize,
) -> Result<Vec<PlannedTask>, TestCaseError> {
    let clone_locks = CloneLocks::default();
    let mut planned_tasks = Vec::new();
    for position in 0..task_count {
        let offset =
            u128::try_from(position).map_err(|problem| fail_with(&problem))?;
        let task_id = numbered_task_id(FIRST_TASK_NUMBER + offset)
            .map_err(|problem| fail_with(&problem))?;
        let title = format!("Leftover task {position}");
        let plan = plan_for(
            folders,
            task_id,
            &title,
            WorktreeLifetime::PerTask,
            origins,
        )
        .map_err(|problem| fail_with(&problem))?;
        create_worktrees(&plan, &clone_locks)
            .map_err(|problem| fail_with(&problem))?;
        for repository in &plan.repositories {
            fs::write(repository.worktree.join(UNCOMMITTED_FILE), "work")
                .map_err(|problem| fail_with(&problem))?;
        }
        planned_tasks.push(PlannedTask { plan });
    }
    Ok(planned_tasks)
}

pub fn add_detached_worktree(
    cached_clone: &Path,
    worktree: &Path,
) -> Result<(), TestCaseError> {
    let worktree_text = worktree.display().to_string();
    run_git(
        cached_clone,
        &["worktree", "add", "--detach", &worktree_text],
    )
    .map_err(|problem| fail_with(&problem))?;
    Ok(())
}

pub fn list_addresses(
    cache_root: &Path,
) -> Result<Vec<String>, TestCaseError> {
    list_cached_repositories(cache_root).map_err(|problem| fail_with(&problem))
}

pub fn first_clone_of(
    planned_tasks: &[PlannedTask],
) -> Result<PathBuf, TestCaseError> {
    let planned = planned_tasks
        .first()
        .ok_or_else(|| TestCaseError::fail("no task was planned"))?;
    Ok(planned.plan.repositories[0].cached_clone.clone())
}
