use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use agon_shared::git::{
    CloneLocks, GIT_DIRECTORY_NAME, WorktreeError,
    make_git_settings_protectable, run_worktree_git,
};

use super::whole_clones::{has_readable_commit, make_whole_clone};
use super::whole_worktrees::add_task_worktree;
use super::worktree_plan::{RepositoryWorktreePlan, WorktreePlan};
use crate::agents::WorkspaceMounts;
use crate::projects::record_clone_address;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WorktreeOrigin {
    Created,
    Reused,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PreparedWorktree {
    pub path: PathBuf,
    pub origin: WorktreeOrigin,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PreparedWorkspace {
    pub mounts: WorkspaceMounts,
    pub worktrees: Vec<PreparedWorktree>,
}

pub fn create_worktrees(
    plan: &WorktreePlan,
    clone_locks: &CloneLocks,
) -> Result<PreparedWorkspace, WorktreeError> {
    ensure_not_blocked(&plan.task_folder)?;
    fs::create_dir_all(&plan.task_folder).map_err(|source| {
        WorktreeError::ChangeFolder {
            path: plan.task_folder.clone(),
            source,
        }
    })?;

    let mut worktrees = Vec::new();
    let mut git_directories = Vec::new();
    for repository in &plan.repositories {
        let origin = prepare_repository_worktree(
            repository,
            &plan.branch,
            clone_locks,
        )?;
        worktrees.push(PreparedWorktree {
            path: repository.worktree.clone(),
            origin,
        });
        let git_directory = repository.cached_clone.join(GIT_DIRECTORY_NAME);
        git_directories.push(resolve_folder(&git_directory)?);
    }

    let mounts = WorkspaceMounts {
        project_folders: list_project_folders(plan),
        task_folder: resolve_folder(&plan.task_folder)?,
        git_directories,
        placeholder_mounts: Vec::new(),
        container_mounts: Vec::new(),
    };
    Ok(PreparedWorkspace { mounts, worktrees })
}

fn list_project_folders(plan: &WorktreePlan) -> Vec<String> {
    let mut project_folders = Vec::new();
    for repository in &plan.repositories {
        if let Some(folder_name) = repository.worktree.file_name() {
            project_folders.push(folder_name.to_string_lossy().into_owned());
        }
    }
    project_folders
}

fn prepare_repository_worktree(
    repository: &RepositoryWorktreePlan,
    branch: &str,
    clone_locks: &CloneLocks,
) -> Result<WorktreeOrigin, WorktreeError> {
    ensure_not_blocked(&repository.worktree)?;
    let git_folder = repository.cached_clone.join(GIT_DIRECTORY_NAME);
    if is_git_checkout(&repository.worktree) {
        make_git_settings_protectable(&resolve_folder(&git_folder)?)?;
        return Ok(WorktreeOrigin::Reused);
    }

    let clone_lock = clone_locks.lock_for(&repository.cached_clone);
    let _exclusive_clone_access = clone_lock.blocking_lock();
    let has_clone = has_readable_commit(&repository.cached_clone)?;
    if !has_clone {
        make_whole_clone(repository)?;
    }
    make_git_settings_protectable(&resolve_folder(&git_folder)?)?;
    if has_clone {
        run_worktree_git(&repository.fetch_command)?;
    }

    let recording =
        record_clone_address(&repository.cached_clone, &repository.address);
    if let Err(source) = recording {
        let path = repository.cached_clone.clone();
        return Err(WorktreeError::ChangeFolder { path, source });
    }
    add_task_worktree(repository, branch)?;
    Ok(WorktreeOrigin::Created)
}

fn ensure_not_blocked(folder: &Path) -> Result<(), WorktreeError> {
    let metadata = match fs::symlink_metadata(folder) {
        Ok(metadata) => metadata,
        Err(problem) if problem.kind() == io::ErrorKind::NotFound => {
            return Ok(());
        }
        Err(source) => {
            let path = folder.to_path_buf();
            return Err(WorktreeError::ResolveFolder { path, source });
        }
    };

    if !metadata.is_dir() {
        return Err(WorktreeError::BlockedFolder(folder.to_path_buf()));
    }
    Ok(())
}

#[must_use]
pub fn is_git_checkout(directory: &Path) -> bool {
    directory.join(GIT_DIRECTORY_NAME).exists()
}

fn resolve_folder(folder: &Path) -> Result<PathBuf, WorktreeError> {
    folder
        .canonicalize()
        .map_err(|source| WorktreeError::ResolveFolder {
            path: folder.to_path_buf(),
            source,
        })
}
