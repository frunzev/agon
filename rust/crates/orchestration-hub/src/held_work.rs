use std::collections::BTreeSet;
use std::io;
use std::path::{Path, PathBuf};

use orchestration_core::identifiers::TaskId;

use crate::branch_names::TASK_BRANCH_PREFIX;
use crate::cached_clones::{cached_clone_folder, list_cached_repositories};
use crate::folder_entries::list_folder_entries;
use crate::folder_removal::is_real_folder;
use crate::task_folder_names::{read_task_id, read_task_id_of_held_folder};
use crate::worktree_commands::list_task_branches_command;
use crate::worktree_roots::WorktreeRoots;
use crate::worktrees::{WorktreeError, read_git_output};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TaskFolder {
    pub folder: PathBuf,
    pub task_id: TaskId,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TaskBranch {
    pub cached_clone: PathBuf,
    pub branch: String,
    pub task_id: TaskId,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnreadableClone {
    pub cached_clone: PathBuf,
    pub reason: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct HeldWork {
    pub task_folders: Vec<TaskFolder>,
    pub task_branches: Vec<TaskBranch>,
    pub unreadable_clones: Vec<UnreadableClone>,
}

impl HeldWork {
    #[must_use]
    pub fn list_task_ids(&self) -> BTreeSet<TaskId> {
        let mut task_ids = BTreeSet::new();
        for task_folder in &self.task_folders {
            task_ids.insert(task_folder.task_id);
        }
        for task_branch in &self.task_branches {
            task_ids.insert(task_branch.task_id);
        }
        task_ids
    }
}

pub fn list_held_work(
    roots: &WorktreeRoots,
) -> Result<HeldWork, WorktreeError> {
    let mut held_work = HeldWork {
        task_folders: list_task_folders(&roots.worktrees_root)?,
        ..HeldWork::default()
    };
    for (_address, cached_clone) in list_real_clones(&roots.cache_root)? {
        match list_task_branches(&cached_clone) {
            Ok(task_branches) => held_work.task_branches.extend(task_branches),
            Err(problem) => {
                held_work.unreadable_clones.push(UnreadableClone {
                    reason: problem.to_string(),
                    cached_clone,
                });
            }
        }
    }
    Ok(held_work)
}

pub(crate) fn list_real_clones(
    cache_root: &Path,
) -> Result<Vec<(String, PathBuf)>, WorktreeError> {
    let addresses = list_cached_repositories(cache_root)
        .map_err(|source| read_folder_error(cache_root, source))?;
    let mut clones = Vec::new();
    for address in addresses {
        let cached_clone = cached_clone_folder(cache_root, &address);
        if is_real_folder(&cached_clone) {
            clones.push((address, cached_clone));
        }
    }
    Ok(clones)
}

fn list_task_folders(
    worktrees_root: &Path,
) -> Result<Vec<TaskFolder>, WorktreeError> {
    let folder_entries = list_folder_entries(worktrees_root)
        .map_err(|source| read_folder_error(worktrees_root, source))?;

    let mut task_folders = Vec::new();
    for folder_entry in folder_entries {
        let folder = folder_entry.path();
        let folder_name = folder_entry.file_name();
        let task_id =
            folder_name.to_str().and_then(read_task_id_of_held_folder);
        if let (true, Some(task_id)) = (is_real_folder(&folder), task_id) {
            task_folders.push(TaskFolder { folder, task_id });
        }
    }
    Ok(task_folders)
}

pub(crate) fn list_task_branches(
    cached_clone: &Path,
) -> Result<Vec<TaskBranch>, WorktreeError> {
    let command = list_task_branches_command(cached_clone);
    let listing = read_git_output(&command)?;
    let mut task_branches = Vec::new();
    for branch in listing.lines() {
        let task_id = branch
            .strip_prefix(TASK_BRANCH_PREFIX)
            .and_then(read_task_id);
        if let Some(task_id) = task_id {
            task_branches.push(TaskBranch {
                cached_clone: cached_clone.to_path_buf(),
                branch: branch.to_owned(),
                task_id,
            });
        }
    }
    Ok(task_branches)
}

pub(crate) fn read_folder_error(
    folder: &Path,
    source: io::Error,
) -> WorktreeError {
    WorktreeError::ReadFolder {
        path: folder.to_path_buf(),
        source,
    }
}
