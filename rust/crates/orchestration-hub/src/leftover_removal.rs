use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use orchestration_core::identifiers::TaskId;

use crate::clone_worktrees::CloneWorktree;
use crate::folder_removal::{is_real_folder, remove_folder};
use crate::held_work::{HeldWork, list_real_clones, list_task_branches};
use crate::task_places::forget_task_place;
use crate::workspace_mounts::GIT_DIRECTORY_NAME;
use crate::worktree_commands::{
    delete_branch_command, list_worktrees_command, prune_worktrees_command,
};
use crate::worktree_roots::WorktreeRoots;
use crate::worktrees::{WorktreeError, read_git_output, run_git};

const WORKTREE_LINE_PREFIX: &str = "worktree ";

#[must_use]
pub fn remove_forgotten_tasks(
    held_work: &HeldWork,
    forgotten_tasks: &BTreeSet<TaskId>,
) -> Vec<WorktreeError> {
    let mut removals = Vec::new();
    for task_folder in &held_work.task_folders {
        if forgotten_tasks.contains(&task_folder.task_id) {
            removals.push(remove_task_folder(&task_folder.folder));
        }
    }

    let mut forgotten_branches = Vec::new();
    let mut touched_clones = BTreeSet::new();
    for task_branch in &held_work.task_branches {
        if forgotten_tasks.contains(&task_branch.task_id) {
            forgotten_branches.push(task_branch);
            touched_clones.insert(task_branch.cached_clone.clone());
        }
    }
    for cached_clone in &touched_clones {
        removals.push(run_git(&prune_worktrees_command(cached_clone)));
    }
    for task_branch in forgotten_branches {
        let deletion = delete_branch_command(
            &task_branch.cached_clone,
            &task_branch.branch,
        );
        removals.push(run_git(&deletion));
    }
    list_problems(removals)
}

pub fn remove_task_folder(task_folder: &Path) -> Result<(), WorktreeError> {
    remove_folder(task_folder)?;
    forget_task_place(task_folder).map_err(|source| {
        WorktreeError::ChangeFolder {
            path: task_folder.to_path_buf(),
            source,
        }
    })
}

#[must_use]
pub fn remove_unused_clones(
    roots: &WorktreeRoots,
    unused_addresses: &[String],
) -> Vec<WorktreeError> {
    let clones = match list_real_clones(&roots.cache_root) {
        Ok(clones) => clones,
        Err(problem) => return vec![problem],
    };

    let mut removals = Vec::new();
    for (address, cached_clone) in clones {
        if unused_addresses.contains(&address) {
            let worktrees_root = &roots.worktrees_root;
            removals.push(remove_idle_clone(&cached_clone, worktrees_root));
        }
    }
    list_problems(removals)
}

fn remove_idle_clone(
    cached_clone: &Path,
    worktrees_root: &Path,
) -> Result<(), WorktreeError> {
    if holds_task_work(cached_clone, worktrees_root)? {
        return Ok(());
    }
    remove_folder(cached_clone)
}

fn holds_task_work(
    cached_clone: &Path,
    worktrees_root: &Path,
) -> Result<bool, WorktreeError> {
    if !list_task_branches(cached_clone)?.is_empty() {
        return Ok(true);
    }
    for folder in list_linked_worktrees(cached_clone)? {
        let worktree = CloneWorktree {
            folder,
            clone_git_folder: cached_clone.join(GIT_DIRECTORY_NAME),
        };
        let is_own_worktree = worktree.find_git_folder().is_some();
        let folder = &worktree.folder;
        if is_own_worktree && is_inside_folder(folder, worktrees_root) {
            return Ok(true);
        }
    }
    Ok(false)
}

fn list_problems(
    removals: Vec<Result<(), WorktreeError>>,
) -> Vec<WorktreeError> {
    removals.into_iter().filter_map(Result::err).collect()
}

fn list_linked_worktrees(
    cached_clone: &Path,
) -> Result<Vec<PathBuf>, WorktreeError> {
    let listing = read_git_output(&list_worktrees_command(cached_clone))?;
    let mut worktrees = Vec::new();
    for line in listing.lines() {
        if let Some(path) = line.strip_prefix(WORKTREE_LINE_PREFIX) {
            worktrees.push(PathBuf::from(path));
        }
    }
    Ok(worktrees)
}

fn is_inside_folder(path: &Path, folder: &Path) -> bool {
    let (Ok(real_path), Ok(real_folder)) =
        (path.canonicalize(), folder.canonicalize())
    else {
        return false;
    };
    let is_below =
        real_path.starts_with(&real_folder) && real_path != real_folder;
    is_below && is_real_folder(path)
}
