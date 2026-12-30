use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use agon_shared::files::remove_folder;
use agon_shared::git::{WorktreeError, has_git_output, run_worktree_git};
use agon_shared::ids::generate_uuid;

use super::worktree_creation::is_git_checkout;
use super::worktree_plan::RepositoryWorktreePlan;
use crate::projects::encode_clone_folder_name;
use crate::tasks::shared::{clone_command, find_any_commit_command};

const UNFINISHED_CLONES: &str = "unfinished clones of";
const HALF_CLONES: &str = "half clones of";

pub(crate) fn has_readable_commit(
    clone: &Path,
) -> Result<bool, WorktreeError> {
    if !is_git_checkout(clone) {
        return Ok(false);
    }
    match has_git_output(&find_any_commit_command(clone)) {
        Err(WorktreeError::GitFailed { .. }) => Ok(false),
        answer => answer,
    }
}

pub(crate) fn make_whole_clone(
    repository: &RepositoryWorktreePlan,
) -> Result<(), WorktreeError> {
    let unfinished_clones = name_folder_beside(repository, UNFINISHED_CLONES);
    remove_folder(&unfinished_clones)?;

    let unfinished_clone = unfinished_clones.join(name_unique_folder());
    run_worktree_git(&clone_command(
        &repository.clone_url,
        &unfinished_clone,
    ))?;
    if !has_readable_commit(&unfinished_clone)? {
        let address = repository.address.clone();
        return Err(WorktreeError::EmptyRepository(address));
    }

    put_half_clone_aside(repository)?;
    move_folder(&unfinished_clone, &repository.cached_clone)?;
    remove_folder(&unfinished_clones)
}

fn put_half_clone_aside(
    repository: &RepositoryWorktreePlan,
) -> Result<(), WorktreeError> {
    let cached_clone = &repository.cached_clone;
    if !cached_clone.exists() || has_readable_commit(cached_clone)? {
        return Ok(());
    }

    let half_clones = name_folder_beside(repository, HALF_CLONES);
    fs::create_dir_all(&half_clones)
        .map_err(|source| change_folder_error(&half_clones, source))?;
    move_folder(cached_clone, &half_clones.join(name_unique_folder()))
}

fn name_folder_beside(
    repository: &RepositoryWorktreePlan,
    purpose: &str,
) -> PathBuf {
    let labelled_address = format!("{purpose} {}", repository.address);
    let folder_name = encode_clone_folder_name(&labelled_address);
    repository.cached_clone.with_file_name(folder_name)
}

pub(crate) fn name_unique_folder() -> String {
    generate_uuid().simple().to_string()
}

fn move_folder(folder: &Path, place: &Path) -> Result<(), WorktreeError> {
    fs::rename(folder, place)
        .map_err(|source| change_folder_error(place, source))
}

fn change_folder_error(folder: &Path, source: io::Error) -> WorktreeError {
    WorktreeError::ChangeFolder {
        path: folder.to_path_buf(),
        source,
    }
}
