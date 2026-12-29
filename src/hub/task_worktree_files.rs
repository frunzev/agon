use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use orchestration_core::repository_files::{FilePreview, RepositoryFile};

use crate::clone_worktrees::CloneWorktree;
use crate::file_previews::{
    MAXIMUM_IMAGE_PREVIEW_BYTES, describe_file_preview,
};
use crate::repository_read_error::RepositoryReadError;
use crate::workspace_mounts::is_git_data;

const WORKTREE_LABEL: &str = "worktree ";
const BRANCH_LABEL: &str = "branch refs/heads/";

#[must_use]
pub(crate) fn find_listed_worktree(
    listing: &str,
    branch: &str,
    clone_git_folder: &Path,
) -> Option<PathBuf> {
    let mut listed_folder = PathBuf::new();
    for line in listing.lines() {
        if let Some(folder) = line.strip_prefix(WORKTREE_LABEL) {
            listed_folder = PathBuf::from(folder);
        }
        if line.strip_prefix(BRANCH_LABEL) != Some(branch) {
            continue;
        }
        let worktree = CloneWorktree {
            folder: listed_folder.clone(),
            clone_git_folder: clone_git_folder.to_path_buf(),
        };
        if worktree.find_git_folder().is_some() {
            return Some(worktree.folder);
        }
    }
    None
}

pub(crate) fn read_worktree_file(
    worktree: &Path,
    path: &str,
) -> Result<RepositoryFile, RepositoryReadError> {
    let not_found = || RepositoryReadError::NotFound(path.to_owned());
    let file = worktree.join(path);
    let Some(folder) = file.parent().filter(|_| !is_git_data(path)) else {
        return Err(not_found());
    };
    let is_inside = is_real_folder_inside(folder, worktree);
    let metadata = match file.symlink_metadata() {
        Ok(metadata) if is_inside => metadata,
        _ => return Err(not_found()),
    };

    if metadata.is_dir() {
        return Err(RepositoryReadError::NotAFile(path.to_owned()));
    }
    let size = metadata.len();
    let preview = if metadata.is_symlink() {
        FilePreview::Link
    } else if !metadata.is_file() {
        return Err(not_found());
    } else if size > MAXIMUM_IMAGE_PREVIEW_BYTES {
        FilePreview::TooLarge
    } else {
        describe_file_preview(&fs::read(&file).map_err(read_failure)?)
    };
    Ok(RepositoryFile {
        path: path.to_owned(),
        size,
        preview,
    })
}

fn is_real_folder_inside(folder: &Path, worktree: &Path) -> bool {
    let real_folders = (folder.canonicalize(), worktree.canonicalize());
    let (Ok(real_folder), Ok(real_worktree)) = real_folders else {
        return false;
    };
    real_folder.starts_with(real_worktree)
}

fn read_failure(problem: io::Error) -> RepositoryReadError {
    RepositoryReadError::ReadFile(problem)
}
