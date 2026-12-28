use std::fs::DirEntry;
use std::path::Path;

use crate::clone_worktrees::CloneWorktree;
use crate::folder_entries::list_folder_entries;
use crate::held_work::{list_real_clones, read_folder_error};
use crate::workspace_mounts::{GIT_DIRECTORY_NAME, WorkspaceMounts};
use crate::worktrees::WorktreeError;

pub fn find_task_mounts(
    task_folder: &Path,
    cache_root: &Path,
) -> Result<WorkspaceMounts, WorktreeError> {
    let folder_entries = list_folder_entries(task_folder)
        .map_err(|source| read_folder_error(task_folder, source))?;

    let mut git_directories = Vec::new();
    for (_address, cached_clone) in list_real_clones(cache_root)? {
        let clone_git_folder = cached_clone.join(GIT_DIRECTORY_NAME);
        if has_worktree_of(&clone_git_folder, &folder_entries) {
            git_directories.push(clone_git_folder);
        }
    }

    Ok(WorkspaceMounts {
        task_folder: task_folder.to_path_buf(),
        git_directories,
        ..WorkspaceMounts::default()
    })
}

fn has_worktree_of(
    clone_git_folder: &Path,
    folder_entries: &[DirEntry],
) -> bool {
    for folder_entry in folder_entries {
        let worktree = CloneWorktree {
            folder: folder_entry.path(),
            clone_git_folder: clone_git_folder.to_path_buf(),
        };
        if worktree.is_named_by_its_clone() {
            return true;
        }
    }
    false
}
